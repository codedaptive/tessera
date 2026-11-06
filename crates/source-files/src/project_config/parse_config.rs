//! Read and validate all five fields once. Any read or JSON failure gives the zero-config default.

use std::fs;
use std::path::Path;

use crate::liquid::json::parse_json;
use crate::liquid::json::JsonKind;

use super::config_warning::config_warning;
use super::extract_extensions::extract_extensions;
use super::extract_pattern_list::extract_pattern_list;
use super::parsed_config::ParsedConfig;
use super::PROJECT_CONFIG_FILENAME;

pub(super) fn parse_config(file: &Path) -> ParsedConfig {
    let Ok(bytes) = fs::read(file) else {
        return ParsedConfig::default();
    };
    // Node decodes invalid UTF-8 with replacement before JSON.parse, rather than treating it as a read failure.
    let parsed = match parse_json(&String::from_utf8_lossy(&bytes).encode_utf16().collect::<Vec<_>>(), false) {
        Some(parsed) => parsed,
        None => {
            // The arena parser reports only failure, so the detail is generic rather than V8-version-specific.
            eprintln!("{}", config_warning(
                file,
                &format!("Ignoring {PROJECT_CONFIG_FILENAME}: not valid JSON"),
                Some("invalid JSON"),
            ));
            return ParsedConfig::default();
        }
    };
    if !parsed.last().is_some_and(|root| matches!(root.kind, JsonKind::Object(_))) {
        return ParsedConfig::default();
    }
    let mut warnings = Vec::new();
    let config = ParsedConfig {
        extensions: extract_extensions(&parsed, &mut warnings),
        include_ignored: extract_pattern_list(&parsed, "includeIgnored", &mut warnings),
        exclude: extract_pattern_list(&parsed, "exclude", &mut warnings),
        include: extract_pattern_list(&parsed, "include", &mut warnings),
        deprioritize: extract_pattern_list(&parsed, "deprioritize", &mut warnings),
    };
    for warning in warnings {
        eprintln!("{}", config_warning(file, &warning, None));
    }
    config
}
