//! A JS/JSX file's code with comments and literal text blanked, for JSX tag scans (4fdda779 jsx-code.ts).

mod blank_ranges;
mod jsx_chars;
mod jsx_code;
mod jsx_lexer;
mod jsx_lexer_children;
mod jsx_lexer_code;
mod jsx_lexer_code_rest;
mod jsx_lexer_code_slash;
mod jsx_lexer_element;
mod jsx_lexer_read;
mod jsx_lexer_tag;
mod jsx_lexer_template;
mod literal_end;

pub use jsx_code::jsx_code;

#[cfg(test)]
mod jsx_code_tests;
