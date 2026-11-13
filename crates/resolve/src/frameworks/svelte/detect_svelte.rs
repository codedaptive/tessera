//! Svelte detection (fork 4fdda779 src/resolution/frameworks/svelte.ts:53-70): a truthy `svelte` or `@sveltejs/kit`
//! entry in `package.json`'s dependencies (devDependencies overriding, as the fork's object spread does), else any
//! `.svelte` file in the index.

use ::resolve_base::context::ResolutionContext;
use serde_json::{Map, Value};

pub(super) fn detect_svelte(ctx: &dyn ResolutionContext) -> bool {
    let declared = ctx
        .read_file("package.json")
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|pkg| {
            let mut deps = Map::new();
            for section in ["dependencies", "devDependencies"] {
                if let Some(Value::Object(entries)) = pkg.get(section) {
                    deps.extend(entries.clone());
                }
            }
            ["svelte", "@sveltejs/kit"]
                .iter()
                .any(|name| deps.get(*name).is_some_and(is_truthy))
        });
    declared || ctx.get_all_files().iter().any(|file| file.ends_with(".svelte"))
}

/// JavaScript truthiness (svelte.ts:60): `""`, `false`, `0` and `null` are falsy; objects and arrays are truthy.
fn is_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::String(text) => !text.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}
