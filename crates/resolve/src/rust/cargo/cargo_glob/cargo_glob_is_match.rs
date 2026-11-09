use super::evaluate_glob;
use super::CargoGlob;
use super::GlobState;

impl CargoGlob {
    pub(crate) fn is_match(&self, path: &str) -> bool {
        if path.is_empty() {
            return false;
        }
        // picomatch.test checks exact equality even when its generated regex cannot match.
        if self.pattern == path {
            return true;
        }
        let path: Vec<_> = path.encode_utf16().collect();
        let matched = !evaluate_glob(
            &self.node,
            &path,
            GlobState {
                position: 0,
                captures: vec![None; self.captures],
            },
        )
        .is_empty();
        if self.negated {
            !matched && !path.iter().any(|u| matches!(u, 10 | 13 | 0x2028 | 0x2029))
        } else {
            matched
        }
    }
}
