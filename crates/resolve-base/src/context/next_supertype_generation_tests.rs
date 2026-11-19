//! Generations distinguish supertype graph states across contexts.

use super::next_supertype_generation::next_supertype_generation;

#[test]
fn zut_next_supertype_generation_is_nonzero_and_increasing() {
    let first = next_supertype_generation();
    let second = next_supertype_generation();
    assert_ne!(first, 0);
    assert_ne!(second, 0);
    assert!(second > first);
}
