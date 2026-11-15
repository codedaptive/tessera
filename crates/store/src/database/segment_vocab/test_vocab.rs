use ::shared::NodeKind;
use crate::database::test_store::node;
use rusqlite::Connection;
use std::path::Path;

pub(in crate::database) fn rows(path: &Path) -> Vec<(String, String)> {
    let raw = Connection::open(path).unwrap();
    let mut query = raw.prepare("SELECT segment, name FROM name_segment_vocab ORDER BY segment, name").unwrap();
    query.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<Result<Vec<_>, _>>().unwrap()
}

pub(in crate::database) fn expected() -> Vec<(String, String)> {
    [("id", "userId"), ("machine", "OrderStateMachine"), ("order", "OrderStateMachine"),
     ("state", "OrderStateMachine"), ("user", "userId")]
        .into_iter().map(|(a, b)| (a.into(), b.into())).collect()
}

pub(in crate::database) fn sample_nodes() -> Vec<::shared::Node> {
    let mut class = node("class", "OrderStateMachine", "a.ts", 1);
    class.kind = NodeKind::Class;
    let mut variable = node("variable", "userId", "a.ts", 2);
    variable.kind = NodeKind::Variable;
    let mut file = node("file", "state-machine.ts", "a.ts", 3);
    file.kind = NodeKind::File;
    let mut import = node("import", "external-unindexed-pkg", "a.ts", 4);
    import.kind = NodeKind::Import;
    vec![class, variable, file, import]
}
