use super::parse_extraction_version;

macro_rules! version_test {
    ($name:ident, $raw:expr, $expected:expr) => {
        #[test]
        fn $name() {
            // fork index.ts:2197-2202
            assert_eq!(parse_extraction_version($raw), $expected);
        }
    };
}

version_test!(decimal, Some("28"), Some(28));
version_test!(leading_whitespace, Some(" 28"), Some(28));
version_test!(trailing_letters, Some("28abc"), Some(28));
version_test!(negative, Some("-3"), Some(-3));
version_test!(positive_sign, Some("+7"), Some(7));
version_test!(letters_only, Some("abc"), None);
version_test!(empty, Some(""), None);
version_test!(absent, None, None);
version_test!(leading_byte_order_mark, Some("\u{feff}28"), Some(28));
version_test!(past_i64, Some("99999999999999999999"), None);
