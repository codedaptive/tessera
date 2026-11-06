//! CLI symbol search, ranking, limits and output through the tools APIs.

mod cut_query_results;
mod print_query_json;
mod print_query_text;
mod query_command;
mod query_limit;
mod query_options;
mod rank_query_results;

use {
    cut_query_results::cut_query_results, print_query_json::print_query_json,
    print_query_text::print_query_text, query_limit::query_limit,
    rank_query_results::rank_query_results,
};
pub(crate) use {query_command::query_command, query_options::QUERY_OPTIONS};

#[cfg(test)]
mod cut_query_results_tests;
#[cfg(test)]
mod print_query_json_tests;
#[cfg(test)]
mod print_query_text_tests;
#[cfg(test)]
mod query_limit_tests;
#[cfg(test)]
mod query_options_tests;
#[cfg(test)]
mod rank_query_results_tests;
