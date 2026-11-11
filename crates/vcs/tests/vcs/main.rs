//! Integration tests of the git spawn: each runs a real process (rule 11). `git_output` against a real
//! repository; `read_child_activity` on live and dead processes; `wait_bounded` on a spinning child and a
//! sleeping one.

mod git_output;
mod read_child_activity;
mod wait_bounded;
