//! `Harness::from_id`: the harness a command-line or manifest id names.

use super::harness::Harness;

impl Harness {
    pub fn from_id(id: &str) -> Option<Harness> {
        Harness::ALL.into_iter().find(|harness| harness.id() == id)
    }
}
