use super::{create_pipe_instance, current_user_sid, dacl_sddl, is_current_user};
use std::os::windows::io::{AsRawHandle, OwnedHandle};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION};

/// Whether the owner of `pipe`'s kernel object, read back from the system, is the current user; and its DACL
/// in SDDL form.
fn pipe_owner_and_dacl(pipe: &OwnedHandle) -> (bool, String) {
    let (mut owner, mut descriptor) = (null_mut(), null_mut());
    // SAFETY: pipe is a valid handle for the call; the owner and the DACL are asked for, the out pointers the
    // call need not fill may be null, descriptor receives one the system allocates, and owner points into it.
    let status = unsafe {
        GetSecurityInfo(
            pipe.as_raw_handle(),
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut descriptor,
        )
    };
    assert_eq!(status, 0, "GetSecurityInfo failed");
    assert!(!owner.is_null(), "the pipe has an owner");
    // SAFETY: owner points into descriptor, which the call filled and which lives until it is freed below.
    let (owned_by_user, dacl) = unsafe { (is_current_user(owner), dacl_sddl(descriptor)) };
    // SAFETY: GetSecurityInfo allocated descriptor with LocalAlloc; it is freed once, here, after owner's last use.
    unsafe { LocalFree(descriptor) };
    (owned_by_user, dacl)
}

mod integration {
    use super::*;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_every_pipe_instance_is_owned_by_and_admits_only_the_current_user() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let name = format!(r"\\.\pipe\tessera-acl-test-{}-{nanos}", std::process::id());
        let sid = current_user_sid().unwrap();
        let first = create_pipe_instance(Path::new(&name), true).unwrap();
        // A later instance of the same name, as accept makes while the first is still held.
        let later = create_pipe_instance(Path::new(&name), false).unwrap();
        // The kernel may store the ACE's generic all mapped to the file-specific FILE_ALL_ACCESS for a pipe
        // object, which SDDL prints as FA; either form is the one ACE allowing the user everything.
        let expected = [format!("D:P(A;;GA;;;{sid})"), format!("D:P(A;;FA;;;{sid})")];
        for (case, pipe) in [("first instance", &first), ("later instance", &later)] {
            let (owned_by_user, dacl) = pipe_owner_and_dacl(pipe);
            assert!(
                owned_by_user,
                "{case}: the owner is not the current user, {sid}"
            );
            assert!(expected.contains(&dacl), "{case}: {dacl}");
        }
    }
}
