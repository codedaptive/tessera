//! One call the fake TESSERA_BIN saw.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeCall {
    pub cwd: String,
    pub home: String,
    pub state: String,
    pub args: Vec<String>,
}
