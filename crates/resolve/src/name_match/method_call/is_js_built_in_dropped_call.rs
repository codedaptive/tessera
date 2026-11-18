//! `is_js_built_in_dropped_call`: does the fork's driver drop a JS-family reference as a library call?

use crate::name_match::exact_name_filters::is_js_family;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// Whether the fork's driver drops `r` before any matching as a common JS library call (`isBuiltInOrExternal`,
/// index.ts:3764-3767): a JS-family or ArkTS reference whose name starts `console.`, `Math.` or `JSON.`. Tessera's
/// driver keeps such a reference, so the receiver-name guesses (`receiver_name_guesses`) refuse it themselves: the
/// fork never guessed a project `log` for `console.log`.
pub(crate) fn is_js_built_in_dropped_call(r: &UnresolvedRef) -> bool {
    (is_js_family(r.language) || r.language == Language::Arkts)
        && ["console.", "Math.", "JSON."]
            .iter()
            .any(|prefix| r.reference_name.starts_with(prefix))
}
