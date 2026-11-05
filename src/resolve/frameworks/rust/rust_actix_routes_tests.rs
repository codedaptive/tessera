use super::rust_actix_routes::rust_actix_routes;

#[test]
fn resource_chain_stops_at_its_enclosing_call_and_next_resource() {
    let text = ".service(web::resource(\"/a\").to(api::a)).route(\"/b\", web::post().to(b))\nweb::resource(\"/c\").route(web::get().to(c))";
    let found = rust_actix_routes("a.rs", text, text);
    assert_eq!(found.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["ANY /a", "GET /c", "POST /b"]);
    assert_eq!(found.references.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["a", "c", "b"]);
}
