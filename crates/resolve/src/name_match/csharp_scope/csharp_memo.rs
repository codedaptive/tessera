//! `CsharpMemo`: C#'s exact-name scope evidence, kept in `ExactNameMemo`.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use super::csharp_namespace_scope::CsharpNamespaceScope;

/// The fork's per-context memos of C#'s exact-name candidate filters (`name-matcher.ts` at 4fdda779), one per
/// resolver: what each file, directory, type and reference site was found to hold, worked out once. `clear` drops
/// everything.
#[derive(Debug, Default)]
pub(crate) struct CsharpMemo {
    /// `CSHARP_SUPERS` (`name-matcher.ts:7928`): a type name's base names.
    pub(super) supers: Mutex<HashMap<String, Arc<Vec<String>>>>,
    /// `CSHARP_STATIC_USINGS` (`7929`): a file's static-using owners, and under `dir:<dir>` a directory's.
    pub(super) static_usings: Mutex<HashMap<String, Arc<HashSet<String>>>>,
    /// `CSHARP_NAMESPACE_SCOPES` (`8043`): a file's namespaces, usings and aliases.
    pub(super) namespace_scopes: Mutex<HashMap<String, Arc<CsharpNamespaceScope>>>,
    /// `CSHARP_PROJECT_USINGS` (`8044`): a directory's project usings, and whether a `.csproj` sits at or above it.
    pub(super) project_usings: Mutex<HashMap<String, Arc<(HashSet<String>, bool)>>>,
    /// `CSHARP_GLOBAL_USINGS` (`8118`): the `global using`s of the `.cs` files under a directory.
    pub(super) global_usings: Mutex<HashMap<String, Arc<HashSet<String>>>>,
    /// `CSHARP_TYPE_ARITY` (`8197`): a type node's declared type-parameter count, by node id.
    pub(super) type_arity: Mutex<HashMap<String, usize>>,
    /// `CSHARP_ANCESTORS` (`8278`): the base names a qualified type derives from.
    pub(super) ancestors: Mutex<HashMap<String, Arc<HashSet<String>>>>,
    /// `NO_RECEIVER_LINES` (`8820`): whether a reference has no receiver on its line, by its file, line, column and
    /// name (the fork keys it by the reference object).
    pub(super) no_receiver_lines: Mutex<HashMap<(String, u32, u32, String), bool>>,
}
