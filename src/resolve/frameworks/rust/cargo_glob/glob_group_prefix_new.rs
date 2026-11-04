use super::GlobGroupPrefix;

impl GlobGroupPrefix {
    pub(super) fn new(input: &[u16], begin: usize, end: usize, operator: Option<u16>) -> Self {
        let mut prefix = Self {
            begin,
            capturing: matches!(operator, None | Some(64)),
            name: None,
            look: None,
        };
        if operator.is_some() || input.get(begin) != Some(&63) {
            return prefix;
        }
        match input.get(begin + 1) {
            Some(61 | 33) => {
                prefix.look = Some((input[begin + 1] == 61, false));
                prefix.capturing = false;
                prefix.begin += 2;
            }
            Some(58) => {
                prefix.capturing = false;
                prefix.begin += 2;
            }
            Some(60) if matches!(input.get(begin + 2), Some(61 | 33)) => {
                prefix.look = Some((input[begin + 2] == 61, true));
                prefix.capturing = false;
                prefix.begin += 3;
            }
            Some(60) => {
                if let Some((name, length)) = named_prefix(&input[begin + 2..end]) {
                    prefix.name = Some(name);
                    prefix.begin += length + 3;
                }
            }
            _ => {}
        }
        prefix
    }
}

fn named_prefix(input: &[u16]) -> Option<(Vec<u16>, usize)> {
    let length = input.iter().position(|u| *u == 62)?;
    let value = &input[..length];
    // Picomatch's group-prefix guard accepts ASCII \w+ here, not arbitrary JS identifier spelling.
    (!value.is_empty()
        && value
            .iter()
            .all(|u| matches!(u, 48..=57 | 65..=90 | 95 | 97..=122)))
    .then(|| (value.to_vec(), length))
}
