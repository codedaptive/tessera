//! A version-seven store, including its original index declarations and reference rows.

use std::path::Path;

use persistence_kit::{BackendConfiguration, EstateConfiguration, IndexDeclaration, RowKey, SqliteStorage, Storage};
use rusqlite::Connection;

pub(crate) fn v7_file(path: &Path) {
    let kit = SqliteStorage::new(EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_owned(),
            busy_timeout_secs: 1.0,
        },
    )).unwrap();
    let mut schema = store::schema::store_schema();
    schema.version = 7;
    schema.migrations.retain(|step| step.to_version <= 7);
    schema.indices.retain(|index| index.table != "unresolved_refs" && index.table != "edges");
    for (table, name, columns) in [
        ("edges", "idx_edges_source_kind", vec!["source", "kind"]),
        ("edges", "idx_edges_target_kind", vec!["target", "kind"]),
        ("edges", "idx_edges_kind", vec!["kind"]),
        ("edges", "idx_edges_provenance", vec!["provenance"]),
        ("unresolved_refs", "idx_unresolved_status_id", vec!["status", "id"]),
        ("unresolved_refs", "idx_unresolved_from_name", vec!["from_node_id", "reference_name"]),
        ("unresolved_refs", "idx_unresolved_name", vec!["reference_name"]),
        ("unresolved_refs", "idx_unresolved_file_path", vec!["file_path"]),
        ("unresolved_refs", "idx_unresolved_file_status_id", vec!["file_path", "status", "id"]),
        ("unresolved_refs", "idx_unresolved_status_tail", vec!["status", "name_tail"]),
        ("unresolved_refs", "idx_unresolved_status_kind_tail", vec!["status", "reference_kind", "name_tail"]),
        ("unresolved_refs", "idx_unresolved_status_kind_name", vec!["status", "reference_kind", "reference_name"]),
        ("unresolved_refs", "idx_unresolved_module_name", vec!["status", "module_parked", "reference_name"]),
        ("unresolved_refs", "idx_unresolved_module_member", vec!["status", "module_parked", "member_tail"]),
    ] {
        schema.indices.push(IndexDeclaration::new(
            name, table, columns.into_iter().map(str::to_owned).collect(),
        ));
    }
    kit.open(&schema).unwrap();
    drop(kit);
    let raw = Connection::open(path).unwrap();
    raw.execute_batch("INSERT INTO nodes (id,kind,name,name_lower,qualified_name,file_path,language,start_line,end_line,start_column,end_column,updated_at) VALUES
        ('a','method','A','a','a.rs::A','a.rs','rust',1,4,4,5,1700000000000),
        ('b','method','B','b','b.rs::B','b.rs','rust',1,4,4,5,1700000000000);
        INSERT INTO unresolved_refs (id,from_node_id,reference_name,reference_kind,line,col,candidates,file_path,language,status,name_tail,member_tail,module_parked) VALUES
        (1,'a','pkg','imports',3,1,'[\"x\"]','a.rs','rust','pending','','pkg',0),
        (2,'a','Base','extends',3,1,'[\"x\"]','a.rs','rust','pending','','Base',0),
        (3,'b','Iface','implements',3,1,'[\"x\"]','b.rs','rust','pending','','Iface',0),
        (4,'b','run','calls',3,1,'[\"x\"]','b.rs','rust','pending','','run',0),
        (5,'a','util.get','calls',3,1,'[\"x\"]','a.rs','rust','failed','get','get',0),
        (6,'a','store.get','calls',3,1,'[\"x\"]','a.rs','rust','failed','module:store','get',1),
        (7,'b','store.put','calls',3,1,'[\"x\"]','b.rs','rust','failed','module:store','put',1),
        (8,'b','store','calls',3,1,'[\"x\"]','b.rs','rust','failed','module:store','store',1),
        (9,'missing','lost.get','calls',3,1,'[\"x\"]','b.rs','rust','failed','get','get',0);").unwrap();
}
