use super::{merge_layer::merge_layer, ProjectKind, ProjectLayer, RegisterOptions};
use std::io::ErrorKind;

type Want = Result<Option<ProjectLayer>, ErrorKind>;

const REFUSED: Want = Err(ErrorKind::InvalidInput);

fn layer(root: &str, base: &str) -> ProjectLayer {
    ProjectLayer { root: root.into(), kind: ProjectKind::Overlay, base: base.into() }
}

#[test]
fn zut_merge_layer_rules() {
    use ProjectKind::{Index, Overlay};
    let old = || Some(layer("/old/root", "/old/base"));
    type Row = (&'static str, Option<ProjectLayer>, bool, Option<ProjectKind>, Option<&'static str>, Want);
    let cases: [Row; 15] = [
        ("overlay root, nothing given", old(), true, None, None, Ok(Some(layer("/r", "/old/base")))),
        ("overlay root, overlay over its base", old(), true, Some(Overlay), Some("/old/base"), Ok(Some(layer("/r", "/old/base")))),
        ("overlay root, overlay with no base", old(), true, Some(Overlay), None, Ok(Some(layer("/r", "/old/base")))),
        ("overlay root, another base", old(), true, None, Some("/b"), REFUSED),
        ("overlay root, overlay over another base", old(), true, Some(Overlay), Some("/b"), REFUSED),
        ("overlay root, index", old(), true, Some(Index), None, REFUSED),
        ("index root, nothing given", None, true, None, None, Ok(None)),
        ("index root, index", None, true, Some(Index), None, Ok(None)),
        ("index root, overlay over a base", None, true, Some(Overlay), Some("/b"), REFUSED),
        ("index root, base only", None, true, None, Some("/b"), REFUSED),
        ("unregistered, overlay over a base", None, false, Some(Overlay), Some("/b"), Ok(Some(layer("/r", "/b")))),
        ("unregistered, overlay with no base", None, false, Some(Overlay), None, REFUSED),
        ("unregistered, index with a base", None, false, Some(Index), Some("/b"), REFUSED),
        ("unregistered, base only", None, false, None, Some("/b"), REFUSED),
        ("unregistered, nothing given", None, false, None, None, Ok(None)),
    ];
    let mut failures = Vec::new();
    for (name, existing, registered, kind, base, want) in cases {
        let opts = RegisterOptions { kind, base: base.map(Into::into), ..RegisterOptions::default() };
        let got = merge_layer(existing, registered, "/r", &opts).map_err(|e| e.kind());
        if got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
