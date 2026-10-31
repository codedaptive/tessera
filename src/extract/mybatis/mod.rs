//! The XML extractor: the fork's `MyBatisExtractor` (`src/extraction/mybatis-extractor.ts`), regex and string
//! scans over the source's UTF-16 units, as the fork's are. MyBatis 3 and iBatis 2 mapper files give a method node
//! per SQL statement; every other XML file gives its file node alone. Crate-internal: `extract_markup_file` is
//! the caller.

mod build_signature;
mod extract_mybatis;
mod find_mapper_root;
mod include_refids;
mod include_target;
mod index_of;
mod line_number;
mod line_starts;
mod mapper_root;
mod preview_sql;
mod qualify_statement;
mod quoted_attr;
mod scan_statements;
mod statement;
mod statement_node;
mod strip_xml_comments;
mod xml_file_node;

pub(crate) use build_signature::build_signature;
pub(crate) use extract_mybatis::extract_mybatis;
pub(crate) use find_mapper_root::find_mapper_root;
pub(crate) use include_refids::include_refids;
pub(crate) use include_target::include_target;
pub(crate) use index_of::index_of;
pub(crate) use line_number::line_number;
pub(crate) use line_starts::line_starts;
pub(crate) use mapper_root::MapperRoot;
pub(crate) use preview_sql::preview_sql;
pub(crate) use qualify_statement::qualify_statement;
pub(crate) use quoted_attr::quoted_attr;
pub(crate) use scan_statements::scan_statements;
pub(crate) use statement::Statement;
pub(crate) use statement_node::statement_node;
pub(crate) use strip_xml_comments::strip_xml_comments;
pub(crate) use xml_file_node::xml_file_node;

#[cfg(test)]
mod build_signature_tests;
#[cfg(test)]
mod extract_mybatis_tests;
#[cfg(test)]
mod find_mapper_root_tests;
#[cfg(test)]
mod include_refids_tests;
#[cfg(test)]
mod include_target_tests;
#[cfg(test)]
mod index_of_tests;
#[cfg(test)]
mod line_number_tests;
#[cfg(test)]
mod line_starts_tests;
#[cfg(test)]
mod mapper_root_tests;
#[cfg(test)]
mod preview_sql_tests;
#[cfg(test)]
mod qualify_statement_tests;
#[cfg(test)]
mod quoted_attr_tests;
#[cfg(test)]
mod scan_statements_tests;
#[cfg(test)]
mod statement_tests;
#[cfg(test)]
mod statement_node_tests;
#[cfg(test)]
mod strip_xml_comments_tests;
#[cfg(test)]
mod xml_file_node_tests;
