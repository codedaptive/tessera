//! `layered_row_id`: depth in the bits above 40, the layer's own row id below.

use super::layered_row_id::{belongs_to_base, decode, encode};

#[test]
fn encode_puts_the_depth_above_forty_bits() {
    assert_eq!(encode(1, 5), 1_099_511_627_781);
    assert_eq!(encode(2, 7), 2_199_023_255_559);
    assert_eq!(encode(0, 42), 42);
}

#[test]
fn decode_splits_depth_and_local_row_id() {
    assert_eq!(decode(1_099_511_627_781), (1, 5));
    assert_eq!(decode(2_199_023_255_559), (2, 7));
    assert_eq!(decode(42), (0, 42));
    assert_eq!(decode(1_099_511_627_775), (0, 1_099_511_627_775));
}

#[test]
fn decode_undoes_encode() {
    for depth in [0, 1, 2, 3, 1000] {
        for local in [1, 2, 99, 1_099_511_627_775] {
            assert_eq!(decode(encode(depth, local)), (depth, local));
        }
    }
}

#[test]
fn ids_below_the_layer_depth_belong_to_the_base() {
    assert!(belongs_to_base(1, 1));
    assert!(belongs_to_base(1, 1_099_511_627_775));
    assert!(!belongs_to_base(1, 1_099_511_627_776));
    assert!(!belongs_to_base(1, 1_099_511_627_781));
    assert!(belongs_to_base(2, 1_099_511_627_781));
    assert!(!belongs_to_base(2, 2_199_023_255_559));
}
