use super::{parse_index_state, IndexState};

macro_rules! state_test {
    ($name:ident, $raw:expr, $expected:expr) => {
        #[test]
        fn $name() {
            // fork index.ts:2184-2189
            assert_eq!(parse_index_state($raw), $expected);
        }
    };
}

state_test!(indexing, Some("indexing"), Some(IndexState::Indexing));
state_test!(complete, Some("complete"), Some(IndexState::Complete));
state_test!(partial, Some("partial"), Some(IndexState::Partial));
state_test!(failed, Some("failed"), Some(IndexState::Failed));
state_test!(absent, None, None);
state_test!(empty, Some(""), None);
state_test!(uppercase, Some("Complete"), None);
state_test!(unknown, Some("done"), None);
