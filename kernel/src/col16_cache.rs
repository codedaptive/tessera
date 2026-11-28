//! Incremental UTF-16 columns for `textutil::col16` on long lines.
//!
//! Counting from the line start on every call is quadratic on a minified file
//! (one line of hundreds of KB): the walker asks for a parent's start, its end
//! far to the right, then each child's start back to the left. So each line
//! keeps checkpoints `(byte, utf16 col)` about every `STRIDE` bytes on char
//! boundaries; a call extends them as far as `byte_pos` when they fall short,
//! then takes the nearest one at or before it and counts only the rest: fewer
//! than `STRIDE` bytes per call.
//!
//! The cache is per thread and holds one source at a time, keyed by the
//! addresses and lengths of `src` and `starts` (only compared, never read).
//! `textutil::line_starts` calls `reset`, so a new source in a reused
//! allocation never answers from a stale entry.

use crate::textutil::utf16_len;
use std::cell::RefCell;
use std::collections::HashMap;

/// Spans shorter than this are counted directly; longer ones use checkpoints.
const STRIDE: usize = 512;

type Key = (usize, usize, usize, usize);

#[derive(Default)]
struct Cache {
    key: Key,
    /// Line start byte -> checkpoints, sorted by byte, the first at the start.
    lines: HashMap<usize, Vec<(usize, usize)>>,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// Drop this thread's checkpoints.
pub fn reset() {
    CACHE.with(|c| c.borrow_mut().lines.clear());
}

/// UTF-16 units in `src[ls..byte_pos]`, for `ls < byte_pos`. Panics where the
/// slice would (`byte_pos` past the end or off a char boundary).
pub fn col16_from(src: &str, starts: &[usize], ls: usize, byte_pos: usize) -> usize {
    let span = &src[ls..byte_pos];
    if span.len() < STRIDE {
        return utf16_len(span);
    }
    let key = (src.as_ptr() as usize, src.len(), starts.as_ptr() as usize, starts.len());
    CACHE.with(|c| {
        let mut cache = c.borrow_mut();
        if cache.key != key {
            cache.key = key;
            cache.lines.clear();
        }
        let points = cache.lines.entry(ls).or_insert_with(|| vec![(ls, 0)]);
        extend(src, points, byte_pos);
        let (at, col) = points[points.partition_point(|&(b, _)| b <= byte_pos) - 1];
        col + utf16_len(&src[at..byte_pos])
    })
}

/// Add checkpoints while the last one is at least `STRIDE` bytes short of
/// `byte_pos`; a last one already past it is left alone.
fn extend(src: &str, points: &mut Vec<(usize, usize)>, byte_pos: usize) {
    let (mut at, mut col) = *points.last().expect("a line's first checkpoint");
    while at + STRIDE <= byte_pos {
        let mut next = at + STRIDE;
        while !src.is_char_boundary(next) {
            next -= 1;
        }
        col += units(&src.as_bytes()[at..next]);
        at = next;
        points.push((at, col));
    }
}

/// UTF-16 units in whole UTF-8 chars: one per lead byte, two for a 4-byte
/// lead (11110xxx, an astral char and so a surrogate pair).
fn units(bytes: &[u8]) -> usize {
    bytes.iter().map(|&b| usize::from(b & 0xC0 != 0x80) + usize::from(b >= 0xF0)).sum()
}

#[cfg(test)]
mod tests {
    use crate::textutil::{col16, line_starts, utf16_len};

    /// 10 bytes, 5 UTF-16 units: 1 + 2 + 3 + 4 bytes; 1 + 1 + 1 + 2 units.
    const UNIT: &str = "a\u{e9}\u{20ac}\u{1d11e}";

    /// Char boundaries of `src` at every `step`th byte, from 0 to `src.len()`;
    /// positions that are not boundaries are skipped.
    fn boundaries(src: &str, step: usize) -> Vec<usize> {
        (0..=src.len()).step_by(step).filter(|&i| src.is_char_boundary(i)).collect()
    }

    #[test]
    fn col16_long_lines() {
        let long = UNIT.repeat(40_000); // 400,000 bytes on one line
        let multi = format!("{long}\nshort\n{}", UNIT.repeat(30_000));
        let other = "x\u{1F600}\u{4e2d}".repeat(50_000); // 8 bytes, 4 units each
        let (s_long, s_multi, s_other) = (line_starts(&long), line_starts(&multi), line_starts(&other));
        let forward = boundaries(&long, 997);
        let backward: Vec<usize> = forward.iter().rev().copied().collect();
        let cases: [(&str, Vec<(&str, &[usize], usize, usize)>); 4] = [
            ("forward", forward.iter().map(|&p| (long.as_str(), &s_long[..], 0, p)).collect()),
            ("backward", backward.iter().map(|&p| (long.as_str(), &s_long[..], 0, p)).collect()),
            (
                "across rows",
                boundaries(&multi, 1_201)
                    .into_iter()
                    .flat_map(|p| [0, 1, 2].map(|r| (r, p)))
                    .filter(|&(r, p)| s_multi.get(r + 1).map_or(true, |&next| p < next))
                    .map(|(r, p)| (multi.as_str(), &s_multi[..], r, p))
                    .collect(),
            ),
            (
                "alternating sources",
                forward
                    .iter()
                    .zip(boundaries(&other, 1_009).into_iter().rev())
                    .flat_map(|(&a, b)| [(long.as_str(), &s_long[..], 0, a), (other.as_str(), &s_other[..], 0, b)])
                    .collect(),
            ),
        ];
        for (name, calls) in cases {
            assert!(calls.len() > 100, "{name}: too few positions");
            for (src, starts, row, pos) in calls {
                let ls = starts[row];
                let want = if pos <= ls { 0 } else { utf16_len(&src[ls..pos]) as u32 };
                assert_eq!(col16(src, starts, row, pos), want, "{name}: row {row} byte {pos}");
            }
        }
        // Worked values from UNIT's 10 bytes = 5 units.
        for (pos, want) in [(400_000, 200_000), (10, 5), (123_450, 61_725), (6, 3), (399_996, 199_998)] {
            assert_eq!(col16(&long, &s_long, 0, pos), want, "byte {pos}");
        }
    }

    /// Spans of 512 bytes or more take the cache path; these must still panic
    /// as the slice `&src[ls..byte_pos]` does.
    #[test]
    #[should_panic]
    fn col16_long_line_past_end_panics() {
        let long = UNIT.repeat(100); // 1,000 bytes
        col16(&long, &line_starts(&long), 0, 1_001);
    }

    #[test]
    #[should_panic]
    fn col16_long_line_inside_char_panics() {
        let long = UNIT.repeat(100);
        col16(&long, &line_starts(&long), 0, 994); // inside the 3-byte U+20AC at 993..996
    }

    /// Before/after measurement, not a test: run with
    /// `CARGO_PROFILE_RELEASE_LTO=false cargo test --release -- --ignored
    /// col16_three_min_js --nocapture` after copying three.min.js into
    /// `codegraph-kernel/target-scratch/`.
    #[test]
    #[ignore]
    fn col16_three_min_js() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/target-scratch/three.min.js");
        let src = std::fs::read_to_string(path).expect("copy three.min.js into target-scratch/");
        let t0 = std::time::Instant::now();
        let out = crate::tsjs::extract("three.min.js", &src, "javascript");
        println!("three.min.js: {} bytes, extract {:?}, ok={}", src.len(), t0.elapsed(), out.is_ok());
    }
}
