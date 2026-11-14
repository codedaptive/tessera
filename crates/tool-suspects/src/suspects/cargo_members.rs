//! `cargo_members`: the workspace members from the crate map, longest directory first (fork `cargoMembers`).

use super::CargoMember;
use std::cmp::Reverse;

/// One member per directory, from `(alias, member directory)` entries. A hyphenated package is in the map under both
/// its `a-b` and `a_b` aliases for one directory, so a later alias replaces the name and the directory keeps its first
/// place. Sorted stably by directory length in UTF-16 units (the fork's `length`), longest first, so the first member
/// whose directory prefixes a path is that file's crate.
pub(crate) fn cargo_members(map: &[(String, String)]) -> Vec<CargoMember> {
    let mut members: Vec<CargoMember> = Vec::new();
    for (alias, member) in map {
        let mut dir = member.as_str();
        while let Some(rest) = dir.strip_prefix("./") {
            dir = rest;
        }
        let dir = if dir == "." { "" } else { dir };
        let name = alias.replace('-', "_");
        match members.iter_mut().find(|m| m.dir == dir) {
            Some(existing) => existing.name = name,
            None => members.push(CargoMember { dir: dir.to_string(), name }),
        }
    }
    members.sort_by_key(|m| Reverse(m.dir.encode_utf16().count()));
    members
}
