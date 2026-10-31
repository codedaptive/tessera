//! `vue_template_calls`: the fork's `vueTemplateCalls` (`src/extraction/vue-template-calls.ts`).

use super::super::super::super::js::js_view;
use super::{mask_sfc, root_template, scan_markup, VueTemplateCall};

/// Every call written in the root `<template>` of the Vue component `source` (UTF-16), in source order, without a
/// template compiler: `<script>` and `<style>` elements and HTML comments are blanked first (offsets kept), then
/// the root template's markup is scanned (`scan_markup`) for the expressions Vue compiles. None in a file without
/// a root template or with a non-HTML one. Ties in offset keep the order they were found in.
pub(crate) fn vue_template_calls(source: &[u16]) -> Vec<VueTemplateCall> {
    let masked = mask_sfc(source);
    let view = js_view(&masked);
    let Some(root) = root_template(&view) else { return Vec::new() };
    let mut calls = Vec::new();
    scan_markup(&masked, &view, root, &mut calls);
    calls.sort_by_key(|c| c.offset);
    calls
}
