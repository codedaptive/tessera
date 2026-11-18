//! `declared_component`: a value a file declares under a component's name, and what it renders (4fdda779
//! frameworks/react.ts:672-698).

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

use super::declared_component_type::DeclaredComponent;
use super::declared_value::declared_value;
use super::lazy_route_component::lazy_route_component;
use super::picked_export::picked_export;
use super::value_loader::value_loader;
use super::wrapped_component::wrapped_component;

/// JavaScript scoping makes `name`, used anywhere in `file_path`, this declaration, never another file's same-named
/// component. `component` is the component of the module a lazy declaration loads (`lazy(() => import('./Chart'))`,
/// its default export or the export its loader picks), or the function the value wraps (`observer(function Login()
/// {…})`). `None` when the file declares no such module-level value (a function or class component is found the
/// usual way). The lazy module's specifier resolves through `cfg`, the caller's project config (its run's).
pub fn declared_component(
    name: &str,
    file_path: &str,
    ctx: &dyn ResolutionContext,
    cfg: &ProjectConfig,
) -> Option<DeclaredComponent> {
    let declaration = declared_value(name, file_path, ctx)?;
    let Some(loaded) = value_loader(&declaration, ctx) else {
        let component = wrapped_component(&declaration, ctx);
        return Some(DeclaredComponent {
            declaration,
            component,
        });
    };
    let mut reads = Vec::new();
    let id = if loaded.member == "default" {
        lazy_route_component(&loaded.spec, file_path, ctx, cfg, &mut reads)
    } else {
        picked_export(
            &loaded.spec,
            &loaded.member,
            file_path,
            ctx,
            cfg,
            &mut reads,
        )
    };
    let component = id.and_then(|id| ctx.get_node_by_id(&id));
    Some(DeclaredComponent {
        declaration,
        component,
    })
}
