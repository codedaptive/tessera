use super::effective_home;
use ::cli_support::ServeEnv;
use ::server_host::daemon::state_dir;
use ::shared::git::canonical_with_missing_tail;
use ::shared::test_support::TempDir;

#[test]
fn injected_home_controls_admission_and_default_state_without_index_or_network_work() {
    let tmp = TempDir::new("cli-effective-home");
    let env = ServeEnv { home: Some(tmp.join("injected")), ..ServeEnv::default() };
    assert_eq!(effective_home(&env), env.home);
    assert_eq!(state_dir(None, effective_home(&env).as_deref()).unwrap(),
        canonical_with_missing_tail(&tmp.join("injected/.codegraph")));
    assert_eq!(state_dir(Some(tmp.join("state").to_str().unwrap()), effective_home(&env).as_deref()).unwrap(),
        canonical_with_missing_tail(&tmp.join("state")));
    assert_eq!(::server_core::anchor::unsafe_index_root_reason(
        env.home.as_deref().unwrap(), effective_home(&env).as_deref()), Some("your home directory"));
    assert!(!tmp.join("injected").exists());
    assert!(!tmp.join("state").exists());
}

#[test]
fn unset_home_uses_the_native_account_for_admission_and_state_without_contacting_a_server() {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "cli::index_commands::effective_home_tests::native_home_child", "--nocapture"])
        .env_remove("HOME").env("TESSERA_TEST_NATIVE_HOME", "1").output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed;"));
}

#[test]
fn native_home_child() {
    if std::env::var_os("TESSERA_TEST_NATIVE_HOME").is_none() { return; }
    assert!(std::env::var_os("HOME").is_none());
    let env = ServeEnv::default();
    let home = effective_home(&env).expect("the native account has a home directory");
    assert!(home.is_absolute());
    assert_eq!(state_dir(None, Some(&home)).unwrap(), canonical_with_missing_tail(&home.join(".codegraph")));
    assert_eq!(::server_core::anchor::unsafe_index_root_reason(&home, effective_home(&env).as_deref()),
        Some("your home directory"));
}
