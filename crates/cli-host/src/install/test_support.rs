use super::{install_command::install_command, install_env::InstallEnv, uninstall_command::uninstall_command};
use shared::test_support::TempDir;
use std::path::Path;

pub(super) struct Fixture { pub temp: TempDir, pub env: InstallEnv }

impl Fixture {
    pub fn new() -> Self {
        let temp = TempDir::new("install");
        let home = temp.join("home");
        let cwd = temp.join("project");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        let current_exe = temp.join("source-tessera");
        std::fs::write(&current_exe, b"tessera executable bytes").unwrap();
        let env = InstallEnv { home, path: Some(temp.join("synthetic-path").display().to_string()), xdg_state_home: None, current_exe, cwd, interactive: false };
        Self { temp, env }
    }
    pub fn home(&self, path: &str) -> std::path::PathBuf { self.env.home.join(path) }
    pub fn dir(&self, path: &str) { std::fs::create_dir_all(self.home(path)).unwrap(); }
    pub fn write(&self, path: &str, text: &str) {
        let path = self.home(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    pub fn install(&self, args: &[&str], input: &str) -> (i32, String, String) { install(&self.env, args, input) }
    pub fn uninstall(&self, args: &[&str]) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = uninstall_command(&owned(args), &self.env, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }
}

fn owned(args: &[&str]) -> Vec<String> { args.iter().map(|s| (*s).to_owned()).collect() }
fn install(env: &InstallEnv, args: &[&str], input: &str) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = install_command(&owned(args), env, &mut input.as_bytes(), &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}
pub(super) fn read(path: impl AsRef<Path>) -> String { std::fs::read_to_string(path).unwrap() }
