//! One call the fake TESSERA_BIN saw.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeCall {
    pub cwd: String,
    pub home: String,
    pub state: String,
    /// CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS as the call saw it, `<unset>` when it was not set.
    pub idle: String,
    pub args: Vec<String>,
}
