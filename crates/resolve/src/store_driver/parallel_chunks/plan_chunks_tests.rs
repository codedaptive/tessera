use super::plan_chunks::plan_chunks;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};

fn batch(paths: &[Option<&str>]) -> Vec<UnresolvedReference> {
    paths.iter().map(|path| UnresolvedReference {
        from_node_id: "source".into(),
        reference_name: "name".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 1,
        file_path: path.map(str::to_owned),
        language: None,
        candidates: None,
        row_id: None,
    }).collect()
}

#[test]
fn zut_empty_batch_has_no_chunks() {
    assert_eq!(plan_chunks(&[], 2), Vec::<std::ops::Range<usize>>::new());
}

#[test]
fn zut_one_file_fits_in_one_chunk() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("a"), Some("a")]), 10), vec![0..3]);
}

#[test]
fn zut_file_longer_than_max_is_not_split() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("a"), Some("a"), Some("a"), Some("a")]), 2), vec![0..5]);
}

#[test]
fn zut_next_run_that_would_overflow_starts_a_chunk() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("a"), Some("b"), Some("c"), Some("c"), Some("c")]), 2), vec![0..2, 2..3, 3..6]);
}

#[test]
fn zut_small_files_are_packed_greedily() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("b"), Some("c"), Some("d"), Some("e")]), 2), vec![0..2, 2..4, 4..5]);
}

#[test]
fn zut_nonconsecutive_runs_of_one_file_are_independent() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("b"), Some("a")]), 2), vec![0..2, 2..3]);
}

#[test]
fn zut_consecutive_missing_paths_form_a_run() {
    assert_eq!(plan_chunks(&batch(&[None, None, Some("a")]), 1), vec![0..2, 2..3]);
}

#[test]
fn zut_zero_max_behaves_as_one() {
    assert_eq!(plan_chunks(&batch(&[Some("a"), Some("b")]), 0), vec![0..1, 1..2]);
}

#[test]
fn zut_generated_batches_cover_whole_runs_and_pack_greedily() {
    for len in 0..=6 {
        for mut encoded in 0..3_usize.pow(len) {
            let mut paths = Vec::new();
            for _ in 0..len {
                paths.push(match encoded % 3 { 0 => None, 1 => Some("a"), _ => Some("b") });
                encoded /= 3;
            }
            let refs = batch(&paths);
            for max in 0..=5 {
                let effective_max = max.max(1);
                let ranges = plan_chunks(&refs, max);
                let mut end = 0;
                for range in &ranges {
                    assert_eq!(range.start, end, "paths={paths:?}, max={max}");
                    assert!(range.start < range.end && range.end <= refs.len(), "paths={paths:?}, max={max}, range={range:?}");
                    if range.start > 0 {
                        assert_ne!(paths[range.start - 1], paths[range.start], "paths={paths:?}, max={max}");
                    }
                    if range.end < refs.len() {
                        assert_ne!(paths[range.end - 1], paths[range.end], "paths={paths:?}, max={max}");
                        let next_len = paths[range.end..].iter().take_while(|p| **p == paths[range.end]).count();
                        assert!(range.len() >= effective_max || range.len() + next_len > effective_max, "paths={paths:?}, max={max}, range={range:?}");
                    }
                    end = range.end;
                }
                assert_eq!(end, refs.len(), "paths={paths:?}, max={max}");
            }
        }
    }
}
