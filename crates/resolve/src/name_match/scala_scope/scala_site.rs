//! `ScalaSite`: the facts about a bare Scala call's site that decide which members it can mean.

use std::cell::OnceCell;
use std::collections::HashSet;

use super::scala_chain_admits::scala_chain_admits;
use super::scala_enclosing_types::scala_enclosing_types;
use super::scala_imported_supertypes::scala_imported_supertypes;
use super::scala_imports::ScalaImports;
use super::scala_local_binder::scala_local_binder;
use super::scala_member_kinds::SCALA_MEMBER_KINDS;
use super::scala_shape::ScalaShape;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// One Scala reference's site. Each fact is read at most once, when a candidate first needs it: the facts belong to
/// the reference, so every candidate shares them.
pub(crate) struct ScalaSite<'a> {
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    shape: OnceCell<ScalaShape>,
    /// The lines of the definition that binds the name itself (`scala_local_binder`).
    binder: OnceCell<Option<(u32, u32)>>,
    imports: OnceCell<ScalaImports>,
    imported_supertypes: OnceCell<HashSet<String>>,
    enclosing_types: OnceCell<Option<HashSet<String>>>,
}

impl<'a> ScalaSite<'a> {
    /// The site of `r`, nothing read yet.
    pub(crate) fn new(r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext) -> ScalaSite<'a> {
        ScalaSite {
            r,
            ctx,
            shape: OnceCell::new(),
            binder: OnceCell::new(),
            imports: OnceCell::new(),
            imported_supertypes: OnceCell::new(),
            enclosing_types: OnceCell::new(),
        }
    }

    /// Whether the bare Scala name can mean `n` at this site (fork `isScalaMemberInScope`, `name-matcher.ts:7677-7728`):
    /// a chain link keeps what its receiver is named after (`scala_chain_admits`); a bare name keeps the rest
    /// (`admits_bare`); a line that does not write the name keeps everything.
    pub(crate) fn admits(&self, n: &Node) -> bool {
        match self.shape.get_or_init(|| ScalaShape::read(self.r, self.ctx)) {
            ScalaShape::Unread => true,
            ScalaShape::Chain(receiver) => scala_chain_admits(n, receiver, self.r, self.ctx),
            ScalaShape::Bare => self.admits_bare(n),
        }
    }

    /// Fork `name-matcher.ts:7700-7727`. A name the enclosing definition binds is that local: only a candidate
    /// inside the binder is kept (`f(true)` is not a case class's field `f`). Otherwise a non-member, an unowned
    /// member or one in the site's file is kept, and a member of another file is kept when its owner is imported
    /// (`import Owner._`, `import Owner.{name}`), when the file imports through a value (whose type it does not say),
    /// when its owner is a supertype of what the file imports or sits in, or when it is one of the types around the
    /// site or their supertypes; at a top-level site, every member is kept.
    fn admits_bare(&self, n: &Node) -> bool {
        let (r, ctx) = (self.r, self.ctx);
        let binder = self.binder.get_or_init(|| {
            scala_local_binder(&r.reference_name, r, ctx).map(|b| (b.start_line, b.end_line))
        });
        if let Some((start, end)) = *binder {
            return n.file_path == r.file_path && n.start_line >= start && n.end_line <= end;
        }
        if !SCALA_MEMBER_KINDS.contains(&n.kind) || n.file_path == r.file_path {
            return true;
        }
        let Some((path, _)) = n.qualified_name.rsplit_once("::") else {
            return true;
        };
        let owner = path.rsplit("::").next().unwrap_or(path);
        let source = || ctx.read_file(&r.file_path).unwrap_or_default();
        let imports = self.imports.get_or_init(|| ScalaImports::read(&source()));
        if imports.owners.iter().any(|o| o == owner)
            || imports.members.contains(&format!("{owner}.{}", r.reference_name))
            || !imports.values.is_empty()
        {
            return true;
        }
        if self
            .imported_supertypes
            .get_or_init(|| scala_imported_supertypes(&source(), &imports.owners, ctx))
            .contains(owner)
        {
            return true;
        }
        self.enclosing_types
            .get_or_init(|| scala_enclosing_types(r, ctx))
            .as_ref()
            .is_none_or(|types| types.contains(owner))
    }
}
