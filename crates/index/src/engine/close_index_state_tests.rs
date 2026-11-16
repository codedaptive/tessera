//! Store-backed tests for closing an interrupted index state.

mod integration {
    use super::super::close_index_state::close_index_state;
    use super::super::engine_test_support::hand_store;
    use crate::status_facts::INDEX_STATE_KEY;

    #[test]
    fn rit_indexing_becomes_complete() {
        // Fork 4fdda779 src/index.ts:1866-1868.
        let (_dir, store) = hand_store("close-index-indexing", &[], &[]);
        store.set_metadata(INDEX_STATE_KEY, "indexing", 1).unwrap();
        close_index_state(&store, 17);
        assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some("complete"));
    }

    #[test]
    fn rit_other_states_are_unchanged() {
        // Fork 4fdda779 src/index.ts:1866-1868.
        let (_dir, store) = hand_store("close-index-other", &[], &[]);
        for state in ["complete", "failed", "partial", "unrecognized"] {
            store.set_metadata(INDEX_STATE_KEY, state, 1).unwrap();
            close_index_state(&store, 17);
            assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some(state), "{state}");
        }
    }

    #[test]
    fn rit_absent_state_remains_absent() {
        // Fork 4fdda779 src/index.ts:1866-1868.
        let (_dir, store) = hand_store("close-index-absent", &[], &[]);
        close_index_state(&store, 17);
        assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap(), None);
    }
}
