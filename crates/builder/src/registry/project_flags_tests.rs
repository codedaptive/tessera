use super::{PROJECT_FLAG_PINNED, PROJECT_FLAG_SEEDED};

#[test]
fn project_flag_bits_are_stable() {
    assert_eq!(PROJECT_FLAG_PINNED, 1);
    assert_eq!(PROJECT_FLAG_SEEDED, 2);
}
