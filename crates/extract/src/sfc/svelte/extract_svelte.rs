//! `extract_svelte`: the fork's `SvelteExtractor` (`src/extraction/svelte-extractor.ts`).

use std::time::Instant;

use super::super::super::js::js_view;
use super::super::super::markup::now_ms;
use super::super::{
    covered_lines, extract_script_block, fold_script_result, pascal_tag_refs, script_blocks,
    sfc_script_language, sfc_skeleton, ScriptFold,
};
use super::{is_module_script, svelte_template_calls, SVELTE_RUNES};
use crate::shared::{ExtractionResult, Language};

/// The extraction of the Svelte component `file_path` with text `source`: its file node holding its component
/// node (named for the file without `.svelte`); each `<script>` block through the kernel as TypeScript
/// (`lang="ts"`) or JavaScript, folded into the component (`fold_script_result`; an instance script is
/// per-instance, a module script is not); the calls in `{…}` template expressions and the PascalCase tags outside
/// `<script>` and `<style>`, as the component's; then every reference to a rune dropped. Offsets are UTF-16 units;
/// `duration_ms` is the wall time of the whole call.
pub(crate) fn extract_svelte(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let units: Vec<u16> = source.encode_utf16().collect();
    let view = js_view(&units);
    let (mut out, component_id) = sfc_skeleton(file_path, &view, Language::Svelte, "svelte", now_ms());
    for block in script_blocks(&view) {
        let attrs = &view[block.attrs.clone()];
        let language = sfc_script_language(attrs, Language::Svelte);
        let result = extract_script_block(file_path, &units[block.content.clone()], language);
        let fold = ScriptFold {
            file_path: file_path.to_string(),
            component_id: component_id.clone(),
            line_offset: block.start_line,
            language: Language::Svelte,
            per_instance: !is_module_script(attrs),
        };
        fold_script_result(result, &fold, &mut out);
    }
    let covered = covered_lines(&view);
    out.unresolved_references.extend(svelte_template_calls(&view, &covered, &component_id, file_path));
    out.unresolved_references.extend(pascal_tag_refs(&view, &covered, &[], &component_id, file_path, Language::Svelte));
    out.unresolved_references.retain(|r| !SVELTE_RUNES.contains(&r.reference_name.as_str()));
    out.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    out
}
