//! `ReferenceResolver::resolve_one_inner`: the strategies' answer for one reference, before the gates.

use super::existence_name::existence_name;
use super::go::match_go_asserted_call;
use super::go::match_go_chained_call;
use super::go::match_go_indexed_call;
use super::has_any_possible_match::has_any_possible_match;
use super::has_any_possible_match_ignoring_case::has_any_possible_match_ignoring_case;
use super::is_go_stdlib_dropped_call::is_go_stdlib_dropped_call;
use super::is_js_built_in_or_external::is_js_built_in_or_external;
use super::match_cfml_component::match_cfml_component;
use super::match_cfml_include::match_cfml_include;
use super::match_lua_require::match_lua_require;
use super::ReferenceResolver;
use crate::cpp::is_cpp_declared_type_ref;
use crate::cpp::CppDeclaredMemos;
use crate::cpp::match_cpp_declared_type;
use crate::js::match_js_super_call;
use crate::name_match::gate_language_match;
use crate::name_match::is_dart_chain_link;
use crate::name_match::is_objc_declared_type_ref;
use crate::name_match::match_by_exact_name;
use crate::name_match::match_dart_chain_link;
use crate::name_match::match_dart_member_read;
use crate::name_match::match_lua_bare_call;
use crate::rust::scope::match_rust_use_bound_name;
use crate::rust::RustCx;
use crate::swift::type_visibility::resolve_swift_qualified_supertype;
use ::resolve_base::types::is_case_insensitive_language;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::ReferenceKind;

impl ReferenceResolver<'_> {
    /// The type a C or C++ class member or alias is declared with is answered first, by C++ name lookup alone
    /// (`match_cpp_declared_type`: a type or no edge). The type an Objective-C struct member or alias is declared
    /// with (exact name only), a Dart member read, a Dart chain link, a Go call through a type assertion, on an
    /// indexed element or on another unnamed receiver (`match_go_asserted_call`, `match_go_indexed_call`,
    /// `match_go_chained_call`: the method on the receiver's type or nothing), a Lua `require` (`match_lua_require`: its module
    /// file or nothing), a bare Lua call through a `local` alias or to a Lua global (`match_lua_bare_call`) and a TS/JS
    /// `super` call a class member makes (`match_js_super_call`, fork index.ts:1746-1747) are answered next; a JS-family built-in or external name
    /// (`is_js_built_in_or_external`) or a Go standard-library package reference (`is_go_stdlib_dropped_call`) is then
    /// dropped; a CFML component path or call on a construction is then
    /// answered by the component or method it names or nothing (`match_cfml_component`), and a CFML include by the
    /// template file it names or nothing (`match_cfml_include`); then authoritative Rust bindings and qualified Swift inheritance precede
    /// admission. An admitted function value bypasses framework resolution; other admitted references enter the
    /// framework pass before ordinary routing. The pre-filter
    /// looks up an ArkTS attribute without its leading dot, a C/C++ global-scope name without its leading `::` and an
    /// Erlang reference without its call-site arity (`existence_name`).
    pub(super) fn resolve_one_inner(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        // Fork src/resolution/index.ts:1693-1695: a C/C++ member's or alias's declared type is a type C++ name lookup
        // finds from the holder, or nothing; it never reaches ordinary routing. The name a macro renames it to where
        // it is written is looked up first, then the name as written: plain and qualified names through the holder's
        // scopes with class bases, the `using`s and namespace aliases before them, the global scope and C's sole
        // visible type, with template parameters naming no type; then the one definition a file including the
        // holder's makes. An alias in the middle of a qualified name and the namespace a macro opens are not followed,
        // and give no edge here where the fork may link.
        if is_cpp_declared_type_ref(r, self.ctx) {
            let memos = CppDeclaredMemos {
                templates: &self.cpp_templates,
                usings: &self.cpp_usings,
                bases: &self.cpp_bases,
                renames: &self.c_macro_renames,
                includers: &self.cpp_includers,
                macros: &self.cpp_macros,
                imports: &self.type_imports,
            };
            return match_cpp_declared_type(r, self.ctx, &memos);
        }
        // Fork src/resolution/index.ts:1697-1698: an ObjC declared type is a visible type; no other strategy sees it.
        if is_objc_declared_type_ref(r) {
            return match_by_exact_name(r, self.ctx, &self.rust, &self.exact, &self.go);
        }
        // A Dart member read (`x.area`) links the getter its receiver's type reaches, as a call, or nothing, never a
        // getter found by its name alone (fork `matchDartMemberRead`, name-matcher.ts:6374-6392, called at
        // index.ts:1715, before the chain link). The answer still passes `gate_answer`.
        if let Some(answer) = match_dart_member_read(r, self.ctx, &self.exact) {
            return answer;
        }
        // A later Dart chain link (`a.withEmail(e).withPassword(p)`) arrives bare: it links the member its typed
        // receiver reaches, or nothing, never a member found by its name alone (fork `matchDartChainLink`,
        // name-matcher.ts:5382-5406, called at index.ts:1719). The answer still passes `gate_answer`.
        if is_dart_chain_link(r, self.ctx, &self.exact) {
            return match_dart_chain_link(r, self.ctx, &self.exact);
        }
        // A Go call through a type assertion (`srv.(KVServer).Range(ctx, in)`), on an indexed element
        // (`schemas[ix].ValidateBytes(data)`) or on any other receiver the extractor keeps no name for (a fluent
        // chain's later link, a call's result, a composite literal) arrives bare: it links the method Go selects on the
        // receiver's type, or nothing, never a method found by its name alone (fork `matchGoAssertedCall`,
        // `matchGoIndexedCall` and `matchGoChainedCall`, name-matcher.ts:26063, :26888, :26939, called in that order at
        // index.ts:1723-1736). The answer still passes `gate_answer`.
        if let Some(answer) = match_go_asserted_call(r, self.ctx, &self.go) {
            return answer;
        }
        if let Some(answer) = match_go_indexed_call(r, self.ctx, &self.go) {
            return answer;
        }
        if let Some(answer) = match_go_chained_call(r, self.ctx, &self.go) {
            return answer;
        }
        // A Lua `require` is its module file or nothing (fork index.ts:2070-2077); a bare Lua call through a `local`
        // alias, or to a Lua global, is decided by the fork's name matcher before any name match (name-matcher.ts:32682-32691).
        if let Some(answer) =
            match_lua_require(r, self.ctx, &self.lua).or_else(|| match_lua_bare_call(r, self.ctx, &self.lua))
        {
            return gate_language_match(answer, r, self.ctx);
        }
        // A TS/JS `super.name(…)` call in a class member links the method the class's ancestry declares, or nothing
        // (fork `matchJsSuperCall`, called at index.ts:1746-1747, before the built-in drop): `super.toString()` with
        // no project ancestor declaring it stays unresolved either way.
        if let Some(answer) = match_js_super_call(r, self.ctx, &self.type_imports) {
            return answer;
        }
        // A JS-family runtime global, library call or React hook, or a Go name through a standard-library package
        // (`fmt.Println`), is no project symbol, whatever its kind: the reference stays unresolved and no strategy,
        // exact name included, sees it (fork index.ts:1774-1778, `isBuiltInOrExternal` :3743-3771, :3830-3846).
        if is_js_built_in_or_external(r, self.ctx, &self.type_imports) || is_go_stdlib_dropped_call(r, self.ctx, &self.go)
        {
            return None;
        }
        // A CFML component path in `extends`, `implements` or `instantiates`, or a call on a construction, is the
        // component or method it names, or nothing (fork index.ts:1786-1803).
        if let Some(answer) = match_cfml_component(r, self.ctx) {
            return answer;
        }
        // A CFML include is a template file or nothing (fork index.ts:1815-1819).
        if let Some(answer) = match_cfml_include(r, self.ctx) {
            return answer;
        }
        // A bare Rust name a `use` renames, or a local binds where it is written, is what the scope says: the renamed
        // item, which no declaration carries by that name (the pre-filter would drop it), or the local (nothing).
        if let Some(bound) = match_rust_use_bound_name(
            r,
            RustCx {
                ctx: self.ctx,
                memo: &self.rust,
            },
        ) {
            return gate_language_match(bound, r, self.ctx);
        }
        // A qualified Swift inheritance entry (`class QC: Kit.Runner`) is the type its path names or nothing: no
        // declaration is named `Kit.Runner`, so the pre-filter would drop it, and a name match on the last segment
        // could only guess past the qualifier.
        if r.language == Language::Swift && is_inheritance_ref(r) && r.reference_name.contains('.')
        {
            let found = resolve_swift_qualified_supertype(r, self.ctx, &self.swift);
            return gate_language_match(found, r, self.ctx);
        }
        let admitted = self.imports.is_some_and(|i| i.admits(r, self.ctx))
            || self
                .frameworks_for(r.language)
                .iter()
                .any(|framework| framework.claims_reference(&r.reference_name));
        // Fork index.ts:1885-1893: PHP, Pascal, CFML, CFScript, CFQuery, COBOL and VB.NET names ignore case (`formatprice` calls
        // `FormatPrice`).
        let name = existence_name(r);
        if !admitted
            && !has_any_possible_match(&name, self.ctx)
            && !(is_case_insensitive_language(r.language) && has_any_possible_match_ignoring_case(&name, self.ctx))
        {
            return None;
        }
        if r.reference_kind == ReferenceKind::FunctionRef {
            return self.resolve_function_value(r);
        }
        self.resolve_framework_or_ordinary(r)
    }
}
