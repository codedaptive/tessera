//! `js_code_binds_name`: whether a function's code binds a name before a line (4fdda779 name-matcher.ts:13719-13741).

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::js_declares_name::js_declares_name;
use super::js_function_code_through::js_function_code_through;
use super::js_name_sites::js_name_sites;
use super::js_parameter_list_names::js_parameter_list_names;

/// Whether the function's code in `file_path`, from its first line through `line` (a reference's, or a JSX tag's),
/// declares `name` with a plain `const`/`let`/`var`, or names it in a parameter list (never a control-flow head's
/// parentheses). Destructuring is not a declaration here: `const { t } = useI18n()` re-binds what a call returns
/// under the same name, which is the same-named function more often than not (name-matcher.ts:13732-13734). The
/// fork memoizes this per context; the answer is the same without it.
pub fn js_code_binds_name(
    name: &str,
    func: &Node,
    file_path: &str,
    line: u32,
    ctx: &dyn ResolutionContext,
) -> bool {
    let text = js_function_code_through(func, file_path, line, ctx);
    let sites = js_name_sites(&text, name);
    (sites.declaration && js_declares_name(&text, name))
        || (sites.parameter && js_parameter_list_names(&text, name))
}
