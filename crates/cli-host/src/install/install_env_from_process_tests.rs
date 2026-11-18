mod integration {
    use super::super::install_env::InstallEnv;
    use std::path::PathBuf;

    #[test]
    fn zit_reads_home_and_the_running_process() {
        let env = InstallEnv::from_process().ok().unwrap();
        assert_eq!(env.home, PathBuf::from(std::env::var("HOME").unwrap()));
        assert_eq!(env.path, std::env::var("PATH").ok());
        assert_eq!(env.current_exe, std::env::current_exe().unwrap());
        assert_eq!(env.cwd, std::env::current_dir().unwrap());
    }
}
