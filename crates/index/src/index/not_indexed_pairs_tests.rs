use super::not_indexed_pairs::not_indexed_pairs;
use ::source_files::ScanSkipStats;

#[test]
fn not_indexed_pairs_records_the_ignored_paths_and_the_extensions_summed() {
    // (row, ignored paths, passed over by extension, the ignored value, the passed-over value)
    #[rustfmt::skip]
    let rows: [(&str, usize, &[(&str, usize)], &str, &str); 2] = [
        ("an empty walk records zeros", 0, &[], "0", "0"),
        ("three ignored; two .xyz and one .foo passed over", 3, &[(".xyz", 2), (".foo", 1)], "3", "3"),
    ];
    for (row, ignored, passed_over, ignored_value, passed_over_value) in rows {
        let mut stats = ScanSkipStats { ignored_paths: ignored, ..ScanSkipStats::default() };
        stats.unsupported_by_extension.extend(passed_over.iter().map(|(ext, count)| (ext.to_string(), *count)));
        assert_eq!(
            not_indexed_pairs(&stats),
            [
                ("not_indexed_ignored_paths", ignored_value.to_string()),
                ("not_indexed_passed_over", passed_over_value.to_string()),
            ],
            "{row}"
        );
    }
}
