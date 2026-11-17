//! The fork's `extractTagBased` (cfml-extractor.ts).

use super::{cfml_grammar, CfmlExtractor};
use ::shared::{ExtractionError, Severity};

impl CfmlExtractor<'_> {
    /// Legacy tag-based CFML: parsed with the cfml grammar and walked tag by tag from the file node (`walk_program`),
    /// then the tag expressions it recorded are extracted. A grammar the parser refuses gives the walker's own
    /// missing-parser code, `parser_error` ("cfml grammar not loaded"), so a grammar that failed to load is never
    /// stored as the file's index data (#2335); a parse that returns no tree gives a `parse_error`.
    pub(super) fn extract_tag_based(&mut self) {
        let mut parser = ::tree_sitter::Parser::new();
        if parser.set_language(&cfml_grammar()).is_err() {
            return self.result.errors.push(error("cfml grammar not loaded", "parser_error"));
        }
        let Some(tree) = parser.parse(self.source, None) else {
            return self.result.errors.push(error("Failed to parse CFML source", "parse_error"));
        };
        let file_id = self.create_file_node();
        self.walk_program(tree.root_node(), &file_id);
        self.extract_tag_expressions();
    }
}

fn error(message: &str, code: &str) -> ExtractionError {
    ExtractionError {
        message: message.into(),
        file_path: None,
        line: None,
        column: None,
        severity: Severity::Error,
        code: Some(code.into()),
    }
}
