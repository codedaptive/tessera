use super::serve_direct;
use ::cli_support::ServeEnv;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::ToolResult;
use serde_json::{json, Value};
use std::io::Cursor;

struct Explore;

impl Tool for Explore {
    fn name(&self) -> &str {
        "codegraph_explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "codegraph_explore", "inputSchema": {"type": "object", "properties": {}}})
    }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text("ran"))
    }
}

fn serve(tools: Option<&str>) -> Vec<Value> {
    let env = ServeEnv {
        tools: tools.map(String::from),
        ..ServeEnv::default()
    };
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Explore));
    let mut out = Vec::new();
    let input = Cursor::new(format!(
        "{}\n{}\n",
        json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
    ));
    serve_direct(&std::env::temp_dir(), &[], registry, &env, input, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn serves_until_input_closes_with_the_processs_allowlist() {
    let _measurements = ::repo_state::measurement_test_lock();
    let open = serve(None);
    assert_eq!(open[0]["result"], json!({}));
    assert_eq!(
        open[1]["result"]["tools"][0]["name"],
        json!("codegraph_explore")
    );
    let trimmed = serve(Some("node"));
    assert_eq!(trimmed[1]["result"]["tools"], json!([]));
    assert_eq!(trimmed.len(), 2);
}

#[test]
fn rit_serve_direct_settles_live_measurement() {
    let _measurements = ::repo_state::measurement_test_lock();
    ::server_host::engine::shutdown_settles_measurement::shutdown_settles_measurement(|| {
        serve_direct(
            &std::env::temp_dir(),
            &[],
            ToolRegistry::new(),
            &ServeEnv::default(),
            Cursor::new(Vec::<u8>::new()),
            Vec::new(),
        ).unwrap();
    });
}
