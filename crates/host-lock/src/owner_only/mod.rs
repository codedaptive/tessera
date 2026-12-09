//! Owner-only security on Windows: a descriptor that the user this process runs as owns and whose DACL allows
//! only that user, for the server's named pipes, its lock and temp files and its state folders; the helpers that
//! build it; and the calls that create a file or folders with it.

mod create_owner_only_dir_all;
#[cfg(test)]
mod create_owner_only_dir_all_tests;
mod create_owner_only_file;
#[cfg(test)]
mod create_owner_only_file_tests;
mod current_user_sid;
#[cfg(test)]
mod current_user_sid_tests;
#[cfg(any(test, feature = "test-support"))]
mod dacl_sddl;
#[cfg(any(test, feature = "test-support"))]
mod is_current_user;
mod owner_only_descriptor;
mod owner_only_folder_sddl;
#[cfg(test)]
mod owner_only_folder_sddl_tests;
mod owner_only_sddl;
#[cfg(test)]
mod owner_only_sddl_tests;
#[cfg(any(test, feature = "test-support"))]
mod path_owner_and_dacl;
mod wide_name;
#[cfg(test)]
mod wide_name_tests;
pub use create_owner_only_dir_all::create_owner_only_dir_all;
pub use create_owner_only_file::create_owner_only_file;
pub use current_user_sid::current_user_sid;
#[cfg(any(test, feature = "test-support"))]
pub use dacl_sddl::dacl_sddl;
#[cfg(any(test, feature = "test-support"))]
pub use is_current_user::is_current_user;
pub use owner_only_descriptor::OwnerOnlyDescriptor;
pub use owner_only_folder_sddl::owner_only_folder_sddl;
pub use owner_only_sddl::owner_only_sddl;
#[cfg(any(test, feature = "test-support"))]
pub use path_owner_and_dacl::path_owner_and_dacl;
pub use wide_name::wide_name;
