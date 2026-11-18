use super::spring_node::spring_node;
use ::shared::{Language, NodeKind};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_millis() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

mod integration {
    use super::*;

    // Fork java.ts:258-270,360-379: one line, columns from 0, no optional facts, stamped `Date.now()`. Reads the clock.
    #[test]
    fn zit_one_line_node_stamped_with_the_current_time() {
        let before = now_millis();
        let n = spring_node("src/A.kt", 7, Language::Kotlin, NodeKind::Route);
        let after = now_millis();
        assert_eq!((n.id.as_str(), n.name.as_str(), n.qualified_name.as_str(), n.file_path.as_str()), ("", "", "", "src/A.kt"));
        assert_eq!((n.kind, n.language, n.start_line, n.end_line, n.start_column, n.end_column), (NodeKind::Route, Language::Kotlin, 7, 7, 0, 0));
        assert_eq!((n.docstring, n.signature, n.visibility, n.is_exported), (None, None, None, None));
        assert_eq!((n.is_async, n.is_static, n.is_abstract), (None, None, None));
        assert_eq!((n.decorators, n.type_parameters, n.return_type), (None, None, None));
        assert!(before <= n.updated_at && n.updated_at <= after, "{before} <= {} <= {after}", n.updated_at);
    }
}
