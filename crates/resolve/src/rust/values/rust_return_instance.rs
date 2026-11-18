//! `rust_return_instance`: method type parameters stay opaque unless an explicit turbofish fixes them.

use crate::rust::calls::rust_trait_of;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::rust_fn_at;
use crate::rust::scopes::split_rust_top_level;
use crate::rust::types::rust_generic_bounds;
use crate::rust::types::rust_is_std_type;
use crate::rust::types::RustTypeKind;
use crate::rust::types::RustTypeRead;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use regex::Regex;
use std::sync::LazyLock;

/// An identifier, with Unicode `\w` after its first ASCII letter or underscore.
static IDENTIFIER: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"[A-Za-z_]\w*"));

pub(crate) fn rust_return_instance(
    mut made: RustWrittenType,
    target: &Node,
    turbofish: Option<&str>,
    read: &RustTypeRead,
    at: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustWrittenType {
    let Ok(re) = IDENTIFIER.as_ref() else {
        return made;
    };
    let names: Vec<String> = re
        .find_iter(&made.text)
        .filter(|m| made.text.as_bytes().get(m.start().wrapping_sub(1)) != Some(&b'\''))
        .map(|m| m.as_str().to_string())
        .collect();
    let generics: Vec<String> = names
        .iter()
        .filter(|n| n.as_str() != "Self" && rust_generic_bounds(n, &made, cx).is_some())
        .cloned()
        .collect();
    if generics.is_empty() {
        return self_return(made, target, read, cx);
    }
    made.opaque = generics.clone();
    let Some(turbofish) = turbofish else {
        return made;
    };
    let Some(scopes) = rust_scopes_of(&made.file, cx) else {
        return made;
    };
    let Some(own) = rust_fn_at(&scopes, made.at) else {
        return made;
    };
    let params: Vec<&str> = split_rust_top_level(&own.generics, b',')
        .into_iter()
        .map(|p| p.split([':', '=']).next().unwrap_or_default().trim())
        .collect();
    let args: Vec<&str> = split_rust_top_level(turbofish, b',')
        .into_iter()
        .filter(|a| !a.starts_with('\''))
        .collect();
    let mut bound = std::collections::HashMap::new();
    for generic in &generics {
        let Some(i) = params.iter().position(|p| *p == generic) else {
            return made;
        };
        let Some(arg) = args.get(i).filter(|a| **a != "_") else {
            return made;
        };
        bound.insert(generic.clone(), arg.to_string());
    }
    if names.iter().any(|n| {
        !bound.contains_key(n)
            && !rust_is_std_type(n)
            && !matches!(n.as_str(), "mut" | "dyn" | "impl")
    }) {
        return made;
    }
    made.text = re
        .replace_all(&made.text, |c: &regex::Captures| {
            bound
                .get(&c[0])
                .cloned()
                .unwrap_or_else(|| c[0].to_string())
        })
        .to_string();
    made.file = r.file_path.clone();
    made.at = at;
    made.opaque.clear();
    made
}

fn self_return(
    mut made: RustWrittenType,
    target: &Node,
    read: &RustTypeRead,
    cx: RustCx,
) -> RustWrittenType {
    if made
        .text
        .trim()
        .trim_start_matches('&')
        .trim_start()
        .trim_start_matches("mut ")
        != "Self"
        || rust_trait_of(target, cx).is_none()
    {
        return made;
    }
    if let RustTypeKind::Named { name, path, args } = &read.kind {
        let mut text = path.clone();
        text.push(name.clone());
        made.text = made.text.replace(
            "Self",
            &format!(
                "{}{}",
                text.join("::"),
                if args.is_empty() {
                    String::new()
                } else {
                    format!("<{args}>")
                }
            ),
        );
        made.file = read.written.file.clone();
        made.at = read.written.at;
    }
    made
}
