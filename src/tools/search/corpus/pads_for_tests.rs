use std::collections::HashMap;

use corpus_kit::engine::{Algorithm, BM25Weighting, TermFreqTable};

use super::match_parameters::MATCH_PARAMETERS;
use super::pad_item::pad_item;
use super::pads_for::pads_for;

#[test]
fn one_pad_per_hundred_documents_and_always_one() {
    assert_eq!(pads_for(0), 1);
    assert_eq!(pads_for(99), 1);
    assert_eq!(pads_for(100), 2);
    assert_eq!(pads_for(20_000), 201);
}

/// The Kit's own weighting over `documents` documents that all hold `common` once (one also holds it many times,
/// in a document far longer than the rest), plus the pads: every document is returned.
fn hits_for_a_term_in_every_document(documents: usize, pads: i64) -> usize {
    let mut freqs: TermFreqTable = HashMap::new();
    let mut lengths = HashMap::new();
    for i in 0..documents {
        let tf = if i == 0 { 40 } else { 1 };
        freqs
            .entry("common".into())
            .or_default()
            .insert(format!("d{i}"), tf);
        lengths.insert(format!("d{i}"), if i == 0 { 5_000 } else { 3 });
    }
    for index in 0..pads {
        let (id, tokens) = pad_item(index);
        freqs
            .entry(tokens[0].clone())
            .or_default()
            .insert(id.clone(), 1);
        lengths.insert(id, 1);
    }
    let (index, terms) = BM25Weighting::build(&freqs, &lengths, MATCH_PARAMETERS);
    let query = BM25Weighting::query_pairs(&["common".to_string()], &terms);
    index.top_k(&query, lengths.len(), Algorithm::Wand).len()
}

#[test]
fn padding_keeps_a_term_in_every_document_reachable() {
    for documents in [100, 101, 999, 5_000] {
        let pads = pads_for(documents as i64);
        assert_eq!(
            hits_for_a_term_in_every_document(documents, pads),
            documents,
            "{documents} documents"
        );
    }
}

#[test]
fn without_padding_the_kit_loses_such_a_term() {
    // The failure the padding exists for (risk R7): every impact rounds to 0, even the 40-fold one, and no posting
    // comes back.
    assert_eq!(hits_for_a_term_in_every_document(5_000, 0), 0);
}
