//! `FakeInstallSystem`: the `InstallSystem` tests inject; it records each call and touches nothing.

use super::install_system::InstallSystem;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// Each call is one line in `calls`: `pick <port_file>`, `stop <state_dir>`, or `<program> <args joined by spaces>`.
/// A `stop` or `run` call whose line is in `fails` returns Err("failed"); otherwise `pick_http_port` returns `port`,
/// `stop_server` returns `running`, and `run` returns "501\n" for `id -u` and empty stdout for anything else. Clones share `calls`, so a test keeps one to read them.
#[derive(Clone)]
pub(crate) struct FakeInstallSystem {
    pub calls: Rc<RefCell<Vec<String>>>,
    pub port: u16,
    pub running: Option<u32>,
    pub fails: Vec<String>,
}

impl FakeInstallSystem {
    pub(crate) fn new() -> FakeInstallSystem {
        FakeInstallSystem { calls: Rc::default(), port: 47123, running: None, fails: Vec::new() }
    }

    /// The calls made so far, in order.
    pub(crate) fn lines(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl InstallSystem for FakeInstallSystem {
    fn pick_http_port(&self, port_file: &Path) -> std::io::Result<u16> {
        self.calls.borrow_mut().push(format!("pick {}", port_file.display()));
        Ok(self.port)
    }

    fn stop_server(&self, state_dir: &Path) -> Result<Option<u32>, String> {
        let line = format!("stop {}", state_dir.display());
        self.calls.borrow_mut().push(line.clone());
        if self.fails.contains(&line) {
            return Err("failed".to_owned());
        }
        Ok(self.running)
    }

    fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        let line = std::iter::once(program).chain(args.iter().copied()).collect::<Vec<_>>().join(" ");
        self.calls.borrow_mut().push(line.clone());
        if self.fails.contains(&line) {
            return Err("failed".to_owned());
        }
        Ok(if line == "id -u" { "501\n".to_owned() } else { String::new() })
    }
}
