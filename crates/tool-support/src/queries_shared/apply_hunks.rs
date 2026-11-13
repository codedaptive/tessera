//! `apply_hunks`: a `--unified=0` patch's hunks attached to the files of the name-status pass (fork
//! diff.ts:277-405).

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use super::strip_prefix::strip_prefix;
use super::{ChangedFile, Hunk, HunkLine, HunkShape, LineRange};

/// Text kept per hunk, and per file, in `Hunk.lines`. A regenerated lockfile can be one hunk of 40,000 lines: its
/// ranges still seed the graph, while the caps bound how much of its text is held in memory. The caps do not decide
/// what seeding sets aside: that reads the hunk's `HunkShape`, counted over every line (fork diff.ts:123-129).
const MAX_HUNK_LINES: usize = 24;
const MAX_FILE_LINES: u32 = 200;

/// `@@ -oldStart[,oldCount] +newStart[,newCount] @@`; a missing count is 1 (fork diff.ts:121).
static HUNK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^@@ -[0-9]+(?:,([0-9]+))? \+([0-9]+)(?:,([0-9]+))? @@")
        .unwrap_or_else(|err| panic!("invalid hunk header regex: {err}"))
});

/// Where the walk of the patch is.
#[derive(Default)]
struct Cursor {
    /// Index in `files` of the file whose hunks are read; `None` for a path not in `files` or `+++ /dev/null`.
    file: Option<usize>,
    /// True while the open hunk is recorded, as the last of `file`'s hunks.
    recording: bool,
    /// True once the open hunk has removed a line that is not blank.
    removed_non_blank: bool,
    /// Pre- and post-image lines the open hunk has still to deliver.
    old_left: u32,
    new_left: u32,
    /// Post-image number of the open hunk's next `+` line.
    next: u32,
    /// Lines kept or dropped so far for the current file, against `MAX_FILE_LINES`.
    kept: u32,
}

/// Attaches each hunk's post-image range, the text the caps keep and its `HunkShape` (always `Some`) to its file,
/// in place. Hunks of a path not in `files`, or of a `+++ /dev/null` (deleted) file, are skipped.
///
/// A hunk's body is read by the counts in its `@@` header: until its pre-image lines (`-` and context) and
/// post-image lines (`+` and context) are all delivered, every line is content. Only a line outside a hunk can be a
/// `+++` or `@@` header, so an added line whose text is `++ b/y.ts` stays a line of its hunk. A `diff --git ` line
/// closes any hunk, met or not: no content line can begin with it.
pub fn apply_hunks(files: &mut [ChangedFile], patch: &str) {
    let by_path: HashMap<String, usize> = files.iter().enumerate().map(|(i, f)| (f.path.clone(), i)).collect();
    let mut cur = Cursor::default();
    for line in patch.split('\n') {
        if line.starts_with("diff --git ") {
            cur = Cursor::default();
            continue;
        }
        if cur.old_left > 0 || cur.new_left > 0 {
            let hunk = cur.file.filter(|_| cur.recording).and_then(|i| files[i].hunks.last_mut());
            read_hunk_line(&mut cur, hunk, line);
            continue;
        }
        if let Some(raw) = line.strip_prefix("+++ ") {
            cur.file = if raw == "/dev/null" { None } else { by_path.get(&strip_prefix(raw)).copied() };
            cur.recording = false;
            cur.kept = 0;
        } else if line.starts_with("@@") {
            open_hunk(files, &mut cur, line);
        }
        // Anything else outside a hunk (`index`, `--- a/x`, rename and mode lines, `\ No newline at end of file`
        // after a hunk's last line) carries nothing.
    }
}

/// Takes a hunk header's counts, even for a skipped file (its body must be consumed as content too), and records
/// the hunk when its file is one of `files`. `+N,0` is a deletion gap after line N (0 at the top): git reports the
/// line before the gap, and the range is flagged so seeding asks for a symbol spanning both sides.
fn open_hunk(files: &mut [ChangedFile], cur: &mut Cursor, line: &str) {
    cur.recording = false;
    let Some(caps) = HUNK_RE.captures(line) else { return };
    let number = |i: usize| caps.get(i).map_or(Some(1), |m| m.as_str().parse::<u32>().ok());
    let (Some(old), Some(start), Some(count)) = (number(1), number(2), number(3)) else { return };
    cur.old_left = old;
    cur.new_left = count;
    cur.next = start;
    let Some(file) = cur.file.map(|i| &mut files[i]) else { return };
    let range = LineRange { start, end: start.saturating_add(count.saturating_sub(1)), deletion: count == 0 };
    file.ranges.push(range);
    file.hunks.push(Hunk { range, lines: Vec::new(), dropped: 0, shape: Some(HunkShape::default()) });
    cur.recording = true;
    cur.removed_non_blank = false;
}

/// One line inside the open hunk, counted against the header's counts. Blank added lines and removed lines are
/// counted into the shape whether or not the caps keep their text. A context line (`--unified=0` asks for none)
/// occupies a line of both images; `\ No newline at end of file` occupies none.
fn read_hunk_line(cur: &mut Cursor, hunk: Option<&mut Hunk>, line: &str) {
    let text = line.get(1..).unwrap_or("");
    match line.as_bytes().first() {
        Some(b'+') if cur.new_left > 0 => {
            cur.new_left -= 1;
            if let Some(hunk) = hunk {
                if let Some(shape) = hunk.shape.as_mut().filter(|_| text.trim().is_empty()) {
                    shape.blank_added.push(cur.next);
                }
                push_line(hunk, HunkLine { n: Some(cur.next), sign: '+', text: text.to_owned() }, &mut cur.kept);
            }
            cur.next = cur.next.saturating_add(1);
        }
        Some(b'-') if cur.old_left > 0 => {
            cur.old_left -= 1;
            if let Some(hunk) = hunk {
                cur.removed_non_blank |= !text.trim().is_empty();
                if let Some(shape) = hunk.shape.as_mut() {
                    shape.removed += 1;
                    shape.removed_all_blank = !cur.removed_non_blank;
                }
                push_line(hunk, HunkLine { n: None, sign: '-', text: text.to_owned() }, &mut cur.kept);
            }
        }
        Some(b' ') if cur.old_left > 0 && cur.new_left > 0 => {
            cur.old_left -= 1;
            cur.new_left -= 1;
            cur.next = cur.next.saturating_add(1);
        }
        _ => {}
    }
}

/// Keeps `line` in `hunk` unless either cap is reached, else counts it as dropped; `kept` counts it either way.
fn push_line(hunk: &mut Hunk, line: HunkLine, kept: &mut u32) {
    let within_file = *kept < MAX_FILE_LINES;
    *kept = kept.saturating_add(1);
    if within_file && hunk.lines.len() < MAX_HUNK_LINES {
        hunk.lines.push(line);
    } else {
        hunk.dropped += 1;
    }
}
