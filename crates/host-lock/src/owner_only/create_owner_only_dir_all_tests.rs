use super::{create_owner_only_dir_all, current_user_sid, path_owner_and_dacl};
use ::shared::test_repo::TempDir;

mod integration {
    use super::*;

    #[test]
    fn zit_missing_folders_are_owner_only_for_their_contents_and_an_existing_one_keeps_its_acl() {
        let tmp = TempDir::new("owner-only-dirs");
        let existing = tmp.join("a");
        std::fs::create_dir(&existing).unwrap();
        let (_, existing_dacl) = path_owner_and_dacl(&existing);
        let sid = current_user_sid().unwrap();
        let leaf = tmp.join("a/b/c");
        create_owner_only_dir_all(&leaf).unwrap();
        // The system may store generic all mapped to FILE_ALL_ACCESS (FA). It may also split an inheritable ACE
        // with generic rights into the mapped one for the folder and an inherit-only (IO) one for its contents.
        // Each form allows only the user, on the folder and everything created under it.
        let expected = [
            format!("D:P(A;OICI;GA;;;{sid})"),
            format!("D:P(A;OICI;FA;;;{sid})"),
            format!("D:P(A;;FA;;;{sid})(A;OICIIO;GA;;;{sid})"),
        ];
        for (case, dir) in [("a/b", tmp.join("a/b")), ("a/b/c", leaf.clone())] {
            let (owned_by_user, dacl) = path_owner_and_dacl(&dir);
            assert!(owned_by_user, "{case}: the owner is not the current user, {sid}");
            assert!(expected.contains(&dacl), "{case}: {dacl}");
        }
        assert_eq!(path_owner_and_dacl(&existing).1, existing_dacl, "a's ACL");
        create_owner_only_dir_all(&leaf).unwrap();
    }
}
