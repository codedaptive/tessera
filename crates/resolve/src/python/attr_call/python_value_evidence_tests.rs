use super::{python_value_evidence, PythonEvidence};

mod integration {
    use super::*;
    // Fork name-matcher.ts:28005-28031.
    #[test]
    fn zit_value_constructor_complete_call_and_await() {
        assert_eq!(python_value_evidence("C(a, f(b))", None), Some(PythonEvidence::Type { name: "C".into(), class_level: false }));
        assert_eq!(python_value_evidence("Pool().acquire()", None), None);
        assert_eq!(python_value_evidence("await C()", None), None);
    }

    #[test]
    fn zit_value_builtin_literals_and_await() {
        for value in ["[]", "'s'", "1", "dict()"] {
            assert_eq!(python_value_evidence(value, None), Some(PythonEvidence::Runtime), "{value}");
        }
        assert_eq!(python_value_evidence("await []", None), None);
    }

    #[test]
    fn zit_value_factory_and_awaited_factory() {
        assert_eq!(python_value_evidence("make()", None), Some(PythonEvidence::Factory { callee: "make".into(), awaited: false }));
        assert_eq!(python_value_evidence("await make()", None), Some(PythonEvidence::Factory { callee: "make".into(), awaited: true }));
    }

    #[test]
    fn zit_value_conditional_arms_both_must_have_evidence() {
        assert_eq!(python_value_evidence("A() if t else B()", None), Some(PythonEvidence::Arms(
            Box::new(PythonEvidence::Type { name: "A".into(), class_level: false }),
            Box::new(PythonEvidence::Type { name: "B".into(), class_level: false }),
        )));
        assert_eq!(python_value_evidence("A() if t else x", None), None);
    }

    #[test]
    fn zit_value_parameter_annotation() {
        assert_eq!(python_value_evidence("cap", Some("def f(self, cap: Capture):")), Some(PythonEvidence::Type { name: "Capture".into(), class_level: false }));
        assert_eq!(python_value_evidence("cap", None), None);
    }
}
