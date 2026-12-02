//! `VbType`: a VB.NET type as the source writes it.

/// A VB.NET declared type: its simple name (no namespace, no type arguments) and whether it is an array (fork
/// vbnet-receivers.ts:42-54).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct VbType {
    pub(crate) name: String,
    pub(crate) array: bool,
    /// The namespaces or types written before the name (`API.Base` in `API.Base.UserDataBase`), lowercased.
    pub(crate) qualifier: Option<Vec<String>>,
    /// Where the name is written, which decides the namespaces it is looked up in.
    pub(crate) file: Option<String>,
    pub(crate) line: Option<u32>,
    /// A supertype named in an `Implements` statement: its members are not the type's own.
    pub(crate) implemented: bool,
    /// The type arguments written with it: `SiteSettings` in `Checker(Of SiteSettings)`.
    pub(crate) args: Option<Vec<VbType>>,
}
