//! `OwnerOnlyDescriptor::new`: the descriptor for the current user.
//!
//! Uses `unsafe` once: `ConvertStringSecurityDescriptorToSecurityDescriptorW`.

use super::{current_user_sid, owner_only_sddl, OwnerOnlyDescriptor};
use std::io;
use std::iter::once;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::FALSE;
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

impl OwnerOnlyDescriptor {
    /// The descriptor of `owner_only_sddl` for the current user's SID.
    pub(super) fn new() -> io::Result<OwnerOnlyDescriptor> {
        let sddl: Vec<u16> = owner_only_sddl(&current_user_sid()?)
            .encode_utf16()
            .chain(once(0))
            .collect();
        let mut descriptor = null_mut();
        // SAFETY: sddl is NUL-terminated UTF-16 that outlives the call; descriptor receives one the system
        // allocates, and a null size pointer is allowed.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(OwnerOnlyDescriptor {
            attributes: SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: descriptor,
                bInheritHandle: FALSE,
            },
        })
    }
}
