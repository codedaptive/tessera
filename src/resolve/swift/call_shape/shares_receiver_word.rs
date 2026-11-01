//! `shares_receiver_word`: is a receiver named after a method's owner?

use std::sync::OnceLock;

use regex::Regex;

use crate::shared::Node;

/// A name's letters and digits, lowercased, a trailing number dropped: `executor1` gives `executor`.
fn flat_word(w: &str) -> String {
    let letters: String = w.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    letters
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .to_ascii_lowercase()
}

/// A name split into its camel-case and separator words of two characters or more.
fn split_camel_case(s: &str) -> Vec<String> {
    static LOWER_UPPER: OnceLock<Regex> = OnceLock::new();
    static ACRONYM: OnceLock<Regex> = OnceLock::new();
    static SEPARATORS: OnceLock<Regex> = OnceLock::new();
    let lower_upper =
        LOWER_UPPER.get_or_init(|| Regex::new(r"([a-z])([A-Z])").expect("valid regex"));
    let acronym = ACRONYM.get_or_init(|| Regex::new(r"([A-Z]+)([A-Z][a-z])").expect("valid regex"));
    let separators = SEPARATORS.get_or_init(|| Regex::new(r"[\s._:/\\]+").expect("valid regex"));
    let spaced = lower_upper.replace_all(s, "$1 $2");
    let spaced = acronym.replace_all(&spaced, "$1 $2");
    separators
        .split(&spaced)
        .filter(|w| w.chars().count() > 1)
        .map(String::from)
        .collect()
}

/// Whether a receiver is named after the owner of `method`, case aside (fork `sharesReceiverWord`): the receiver's last
/// segment is the owner's name (`cbsecurity` for CBSecurity, a trailing number aside), or they share a word of three
/// letters or more (`web_push_request` for WebPushRequest, `decodedImage` for UIImage). Two-letter words are class
/// prefixes (`SD`, `NS`, `UI`), not names.
pub(crate) fn shares_receiver_word(receiver: &str, method: &Node) -> bool {
    let Some((owner_path, _)) = method.qualified_name.rsplit_once("::") else {
        return false;
    };
    let owner = owner_path.rsplit(['.', ':']).next().unwrap_or(owner_path);
    let last = receiver.rsplit('.').next().unwrap_or(receiver);
    if flat_word(last) == flat_word(owner) {
        return true;
    }
    let owner_words: Vec<String> = split_camel_case(owner_path)
        .iter()
        .map(|w| flat_word(w))
        .filter(|w| w.len() > 2)
        .collect();
    split_camel_case(receiver)
        .iter()
        .any(|w| owner_words.contains(&flat_word(w)))
}
