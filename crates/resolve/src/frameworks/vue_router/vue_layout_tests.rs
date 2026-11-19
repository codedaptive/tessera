use super::vue_layout::VueLayout;

// Fork vue-router.ts:89-92.
#[test]
fn zut_layout_equality_includes_the_import_specifier() {
    let layout = VueLayout { component: "Layout".into(), spec: Some("@/layout".into()) };
    assert_eq!(layout, layout.clone());
    assert_ne!(layout, VueLayout { component: "Layout".into(), spec: None });
}
