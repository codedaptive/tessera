use super::builder_client_test_support::assert_sends_folder;

mod integration {
    use super::*;

    #[test]
    fn seed_worktree_in_sends_its_folder() {
        assert_sends_folder(|client, folder| {
            client.seed_worktree_in("/x/r", folder);
        });
    }
}
