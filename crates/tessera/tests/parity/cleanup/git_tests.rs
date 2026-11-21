//! Every git that `git()` runs has automatic maintenance and garbage collection off.
use crate::test_dir::TestDir;

use super::git::git;

macro_rules! git_config_cases {
    ($( $name:ident: $key:literal => $expected:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let dir = TestDir::new("git-auto-maintenance");
                git(&dir.path, &["init", "--quiet"]);
                assert_eq!(
                    git(&dir.path, &["config", "--default", "unset", "--get", $key]),
                    $expected
                );
            }
        )+
    };
}

git_config_cases! {
    maintenance_auto: "maintenance.auto" => "false",
    gc_auto: "gc.auto" => "0",
}
