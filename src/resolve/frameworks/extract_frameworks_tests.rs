use super::{
    extract_frameworks,
    test_support::{reference, Stub},
    FrameworkResolver,
};
use crate::shared::Language;
use std::sync::Arc;

#[test]
fn extraction_uses_languages_not_resolve_languages_and_keeps_reference_identity_order() {
    let first = reference("first");
    let second = reference("second");
    let items: Vec<Arc<dyn FrameworkResolver>> = vec![
        Arc::new(Stub {
            languages: Some(vec![Language::Swift]),
            resolving: Some(vec![]),
            references: vec![first.clone()],
            ..Default::default()
        }),
        Arc::new(Stub {
            references: vec![second.clone()],
            ..Default::default()
        }),
        Arc::new(Stub {
            languages: Some(vec![]),
            references: vec![reference("excluded")],
            ..Default::default()
        }),
    ];
    assert_eq!(
        extract_frameworks("App/Caller.swift", "", Language::Swift, &items).references,
        [first, second]
    );
}
