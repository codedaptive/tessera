use super::{create_owner_only_file, current_user_sid, path_owner_and_dacl};
use ::shared::test_repo::TempDir;
use std::io::{ErrorKind, Write};

mod integration {
    use super::*;

    #[test]
    fn zit_a_new_file_is_owned_by_and_admits_only_the_current_user_and_is_never_created_twice() {
        let tmp = TempDir::new("owner-only-file");
        let path = tmp.join("record");
        let sid = current_user_sid().unwrap();
        let mut file = create_owner_only_file(&path).unwrap();
        file.write_all(b"first").unwrap();
        drop(file);
        assert_eq!(std::fs::read(&path).unwrap(), b"first");
        let (owned_by_user, dacl) = path_owner_and_dacl(&path);
        assert!(owned_by_user, "the owner is not the current user, {sid}");
        // The system may store generic all mapped to the file-specific FILE_ALL_ACCESS, which SDDL prints as
        // FA; either form is the one ACE allowing the user everything.
        let expected = [format!("D:P(A;;GA;;;{sid})"), format!("D:P(A;;FA;;;{sid})")];
        assert!(expected.contains(&dacl), "{dacl}");
        let again = create_owner_only_file(&path).unwrap_err();
        assert_eq!(again.kind(), ErrorKind::AlreadyExists, "{again}");
        assert_eq!(std::fs::read(&path).unwrap(), b"first");
    }
}
