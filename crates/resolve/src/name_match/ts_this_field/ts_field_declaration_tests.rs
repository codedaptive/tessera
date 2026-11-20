use super::ts_field_declaration::ts_field_declaration;
use super::ts_field_read::TsFieldRead;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    fn declaration(source: &str, field: &str) -> Option<String> {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.ts", source);
        let mut cls = node("a", NodeKind::Class, "Service", "Service", "a.ts", Language::Typescript, 1);
        cls.end_line = 8;
        match ts_field_declaration(&cls, field, &ctx)? {
            TsFieldRead::Type(type_name) => Some(type_name),
            TsFieldRead::Unhandled => None,
        }
    }

    // Fork name-matcher.ts:30312-30357,30371-30383; probe c2a.
    #[test] fn zit_typed_field_declaration() {
        assert_eq!(declaration("class Service {\n next: Service;\n register() { this.next.register(); }\n}\n", "next").as_deref(), Some("Service"));
    }
    // Fork :30312-30357,30371-30383; probe c3.
    #[test] fn zit_constructed_field_declaration() {
        assert_eq!(declaration("class Service {\n constructor() {\n this.child = new Service();\n }\n}\n", "child").as_deref(), Some("Service"));
    }
    // Fork :30312-30357 picks the first matching line.
    #[test] fn zit_first_matching_line_wins() {
        assert_eq!(declaration("class Service {\n next: First;\n next: Second;\n}\n", "next").as_deref(), Some("First"));
    }
    // Fork :30276-30279,30371-30383; the port declines unsupported value types.
    #[test] fn zit_unhandled_stops_before_later_type() {
        assert_eq!(declaration("class Service {\n next: typeof DraftHub;\n next: Service;\n}\n", "next"), None);
    }
    // Fork :30109-30115,30221-30237 scans strings as source; a string is not a field declaration.
    #[test]
    #[ignore = "fork treats the string literal as a field declaration"]
    fn zit_string_literal_is_not_a_field_declaration() {
        assert_eq!(declaration("class Service {\n label = 'next: Other';\n next: Service;\n}\n", "next").as_deref(), Some("Service"));
    }
    // Fork :30312-30357 finds no absent field.
    #[test] fn zit_absent_field_has_no_declaration() {
        assert_eq!(declaration("class Service {\n other: Service;\n}\n", "next"), None);
    }
}
