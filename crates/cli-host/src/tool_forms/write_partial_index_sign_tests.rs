use super::write_partial_index_sign::write_partial_index_sign;
use tool_support::folder::PARTIAL_INDEX_SIGN;

#[test]
fn zut_sign_follows_the_answer_on_its_stream() {
    let sign = PARTIAL_INDEX_SIGN;
    let rows: [(&str, String, String); 5] = [
        ("", format!("{sign}\n"), "".into()),
        ("report\n", format!("\n{sign}\n"), "".into()),
        ("report", format!("\n\n{sign}\n"), "".into()),
        ("{\n  \"a\": 1\n}\n", "".into(), format!("{sign}\n")),
        ("[1, 2]\n", "".into(), format!("{sign}\n")),
    ];
    for (answer, want_out, want_err) in rows {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        write_partial_index_sign(answer, &mut out, &mut err);
        let got = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert_eq!(got, (want_out, want_err), "answer {answer:?}");
    }
}
