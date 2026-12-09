//! Finite index maintenance commands and their process supervision.

mod index_maintenance_command;
pub use index_maintenance_command::index_maintenance_command;
mod index_command_busy_timeout;
use index_command_busy_timeout::INDEX_COMMAND_BUSY_TIMEOUT;
mod build_index;
use build_index::build_index;
mod with_index_writer;
use with_index_writer::with_index_writer;
mod with_released_index_writer;
use with_released_index_writer::with_released_index_writer;
mod init_data_dir_notice;
use init_data_dir_notice::init_data_dir_notice;
mod foreign_db_remedy;
use foreign_db_remedy::foreign_db_remedy;
mod run_init;
use run_init::run_init;
mod run_index;
use run_index::run_index;
mod run_sync;
use run_sync::run_sync;
mod report_sync_answer;
use report_sync_answer::report_sync_answer;
mod print_sync_result;
use print_sync_result::print_sync_result;
mod run_uninit;
use run_uninit::run_uninit;
#[cfg(test)]
mod with_released_index_writer_tests;
#[cfg(test)]
mod init_data_dir_notice_tests;
#[cfg(test)]
mod index_maintenance_command_tests;
#[cfg(test)]
mod build_index_tests;
#[cfg(test)]
mod with_index_writer_tests;
#[cfg(test)]
mod foreign_db_remedy_tests;
#[cfg(test)]
mod run_init_tests;
#[cfg(test)]
mod run_index_tests;
#[cfg(test)]
mod run_sync_tests;
#[cfg(test)]
mod report_sync_answer_tests;
#[cfg(test)]
mod print_sync_result_tests;
#[cfg(test)]
mod run_uninit_tests;
mod update_index_error_log;
use update_index_error_log::update_index_error_log;
#[cfg(test)]
mod update_index_error_log_tests;
mod index_command_help;
use index_command_help::index_command_help;
#[cfg(test)]
mod index_command_help_tests;
mod offer_watch_fallback;
use offer_watch_fallback::offer_watch_fallback;
mod with_command_supervision;
use with_command_supervision::with_command_supervision;
#[cfg(test)]
mod with_command_supervision_tests;
#[cfg(test)]
mod offer_watch_fallback_tests;
