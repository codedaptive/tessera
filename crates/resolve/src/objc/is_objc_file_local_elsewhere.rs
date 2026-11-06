//! `is_objc_file_local_elsewhere`: is a node a C type or global another Objective-C source file keeps to itself?

use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// The file extensions of a C-family translation unit (fork `C_SOURCE_EXT`): what such a file defines `static` or at
/// file scope is its own, unlike a header's, which every file that includes it holds.
const SOURCE_EXTENSIONS: [&str; 7] = ["c", "cc", "cpp", "cxx", "c++", "m", "mm"];

/// Whether `n` is a C type or global (a struct, union, enum, type alias, variable or constant) that an Objective-C source
/// file other than the reference's defines, which no other file can name (fork `isObjcFileLocalElsewhere`). It leaves
/// the candidates before one is picked, so a global's declaration in a header (Hammerspoon's
/// `extern NSString *MJConfigFile;` in variables.h) stands for the definition in variables.m.
pub(crate) fn is_objc_file_local_elsewhere(n: &Node, r: &UnresolvedRef) -> bool {
    let file_local = matches!(
        n.kind,
        NodeKind::Struct
            | NodeKind::Union
            | NodeKind::Enum
            | NodeKind::TypeAlias
            | NodeKind::Variable
            | NodeKind::Constant
    );
    let source = n
        .file_path
        .rsplit_once('.')
        .is_some_and(|(_, ext)| SOURCE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()));
    n.language == Language::Objc && n.file_path != r.file_path && file_local && source
}
