//! The credited file list follows the files shown in the answer.
use serde_json::json;
use super::indexed_repo::IndexedRepo;
use super::tokens_saved_session::{args, call, repo, Credit, TestSavings};

// SHA-256 of the fixture bytes, calculated independently of the tool's hash implementation.
fn hashes(paths: &[String]) -> Credit {
    let values = [
        ("src/hit00.ts", "78951ad1fe65f469eb503274d85dcd4628aace65bb7dc4214d80d6ea43707cd5"),
        ("src/hit01.ts", "e1a2e3f7fecdb123df948dccdb359eb47145a818d1c0389f0e42fdabde1c6eb6"),
        ("src/hit02.ts", "9b6e793112238be8db1be7c7455823b163cddab63b5e23273df694cef802b6aa"),
        ("src/hit03.ts", "9d7dcec06ea074977b89154bed35577f73d2a4b15c5684dfb5f163f4cb2de0b3"),
        ("src/hit04.ts", "0e6734d9f1e60dc923f3adbcbf1cbbe7a8f92d30ea684fdcbe380327b9fbddfb"),
        ("src/hit05.ts", "a500b467187ba7ccf543b41de19a7706e7fd0f2f7bf6a04fb4040e18a3e15784"),
        ("src/hit06.ts", "fdb29b52ad9021295169be6bc85e590142616a388a7741a33bcc25202dd0e7fd"),
        ("src/hit07.ts", "5b741d42c94addcb046caf4a6899765ec544c458f95ae0ad58f14477ee7132a7"),
        ("src/hit08.ts", "4dee6edc9367a8657990e106c74a9e76ffe9b4edc4a33cea58ab3dd828bf5898"),
        ("src/hit09.ts", "322ba914584c102425444b044a6fa7b650043903d8abe57064dab7e572bf8f3d"),
        ("src/hit10.ts", "1de166660c4a75f5ccccd67e4933920c90da2c8a3f44551e9a49a2b775ba33d7"),
        ("src/hit11.ts", "e938ad00d3ee8b8091377206ab777eab420f496ba5c45d61870411cffb94610c"),
        ("src/alpha.ts", "3ec20e4d2e02e79f31fbd654a956c6edf233ea512a495cee0e2b52d8852db2e9"),
        ("src/beta.ts", "83ade469dd3918ab5edb5d39d28d23dee7796af799572c43541bc7fa7b3dbfbd"),
    ];
    paths.iter().map(|path| {
        let hash = values.iter().find(|(name, _)| *name == path).unwrap().1;
        (path.clone(), hash.to_string())
    }).collect()
}

#[test]
fn tokens_saved_baseline_search_caps_distinct_files_in_shown_order() {
    let files: Vec<_> = (0..12).map(|i| (
        format!("src/hit{i:02}.ts"),
        format!("export function commonToken{i:02}() {{ return {i}; }}\n"),
    )).collect();
    let refs: Vec<_> = files.iter().map(|(path, text)| (path.as_str(), text.as_str())).collect();
    let repo = IndexedRepo::new("tokens-saved-cap", &refs);
    let savings = TestSavings::new(false);
    let result = call(&repo, "search", json!({"query": "commonToken", "limit": 20}), Some(&savings));
    let text = &result.content[0].text;
    let mut shown: Vec<_> = files.iter().map(|(path, _)| (text.find(path).expect("missing search hit"), path.clone())).collect();
    shown.sort_by_key(|(position, _)| *position);
    let expected: Vec<_> = shown.into_iter().take(8).map(|(_, path)| path).collect();
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1);
    assert_eq!(credits[0], hashes(&expected));
}

#[test]
fn tokens_saved_baseline_callers_follow_shown_callers_and_repeat_credits_zero() {
    let repo = repo();
    let savings = TestSavings::new(false);
    let first = call(repo, "callers", args("callers"), Some(&savings));
    let text = &first.content[0].text;
    let mut shown: Vec<_> = ["src/alpha.ts", "src/beta.ts"].into_iter()
        .map(|path| (text.find(path).expect("missing caller"), path.to_string())).collect();
    shown.sort_by_key(|(position, _)| *position);
    let paths: Vec<_> = shown.into_iter().map(|(_, path)| path).collect();
    assert!(!text.contains("src/target.ts"), "{text}");
    let expected = hashes(&paths);
    call(repo, "callers", args("callers"), Some(&savings));
    assert_eq!(*savings.credits.lock().unwrap(), vec![expected.clone(), expected]);
    let records = savings.records.lock().unwrap();
    assert_eq!(records.len(), 2);
    assert!(records[0].3 > 0);
    assert_eq!(records[1].3, 0);
}
