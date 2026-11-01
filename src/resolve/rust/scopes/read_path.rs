//! `read_path`: a path written in a pattern, as its segments.

use super::angle_close::angle_close;
use super::ident_at::ident_at;
use super::skip_space::skip_space;

/// The path at `at` (`Commands::Build`, `Self::A`, through a turbofish `Foo::<T>::Bar`) as its segments, and the offset
/// after it (the fork's `readPath`).
pub(super) fn read_path(code: &str, at: usize) -> (Vec<&str>, usize) {
    let b = code.as_bytes();
    let mut segments = Vec::new();
    let mut p = at;
    while let Some(id) = ident_at(code, p) {
        segments.push(id);
        p += id.len();
        let mut q = skip_space(b, p);
        if !b[q..].starts_with(b"::") {
            break;
        }
        q = skip_space(b, q + 2);
        if b.get(q) == Some(&b'<') {
            let Some(end) = angle_close(b, q, b.len()) else {
                break;
            };
            p = end + 1;
            q = skip_space(b, p);
            if !b[q..].starts_with(b"::") {
                break;
            }
            q = skip_space(b, q + 2);
        }
        p = q;
    }
    (segments, p)
}
