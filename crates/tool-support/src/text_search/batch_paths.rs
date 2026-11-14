/// Port of grep-core.ts `batchPaths`: budget UTF-8 argv bytes, including one separator per path.
pub fn batch_paths(paths: &[String], max_bytes: usize) -> Vec<Vec<String>> {
    let mut batches = Vec::new();
    let mut current = Vec::new();
    let mut bytes = 0;
    for path in paths {
        let cost = path.len() + 1;
        if !current.is_empty() && bytes + cost > max_bytes {
            batches.push(std::mem::take(&mut current));
            bytes = 0;
        }
        current.push(path.clone());
        bytes += cost;
    }
    if !current.is_empty() {
        batches.push(current);
    }
    batches
}
