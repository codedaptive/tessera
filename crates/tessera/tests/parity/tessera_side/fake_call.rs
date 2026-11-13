//! One call the fake TESSERA_BIN saw.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeCall {
    pub cwd: String,
    pub home: String,
    pub state: String,
    /// CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS as the call saw it, `<unset>` when it was not set.
    pub idle: String,
    /// CODEGRAPH_BUILDER_COLD_BUILD_DELAY_MS as the call saw it, `<unset>` when it was not set.
    pub delay: String,
    /// CODEGRAPH_BUILDER_EXIT_GRACE_MS as the call saw it, `<unset>` when it was not set.
    pub grace: String,
    pub args: Vec<String>,
}
