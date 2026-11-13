//! `AreaTests::as_str`: the test signal's name in a report.

use super::AreaTests;

impl AreaTests {
    /// The test signal as the report prints it.
    pub fn as_str(self) -> &'static str {
        match self {
            AreaTests::Changed => "changed",
            AreaTests::Stale => "stale",
            AreaTests::Untested => "none",
            AreaTests::Na => "na",
        }
    }
}
