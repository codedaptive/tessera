use serde_json::Map;

use crate::shared::Language;
use crate::tools::project::test_project::TestProject;

use super::handle_status::handle_status;

#[test]
fn answers_the_status_text_of_the_project() {
    let project = TestProject::new("status", &[("a.rs", Language::Rust, 2)], false);
    let result = handle_status(&project.open(), &Map::new(), None);
    assert!(!result.is_error);
    let text = &result.content[0].text;
    assert!(text.starts_with("**CodeGraph Status**\n\n**Files indexed:** 1\n**Total nodes:** 2\n"));
    assert!(text.ends_with("**Languages:**\n- rust: 1"), "{text}");
}
