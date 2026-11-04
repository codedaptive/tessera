use super::balanced_end;

pub(super) fn split_glob(input: &[u16], separator: u16) -> Vec<&[u16]> {
    let mut parts = Vec::new();
    let mut begin = 0;
    let mut index = 0;
    while index < input.len() {
        match input[index] {
            92 => {
                index += 2;
                continue;
            }
            34 => {
                index += 1;
                while index < input.len() && input[index] != 34 {
                    index += 1;
                }
            }
            open @ (40 | 91 | 123) => {
                let close = match open {
                    40 => 41,
                    91 => 93,
                    _ => 125,
                };
                if let Some(end) = balanced_end(input, index, open, close) {
                    index = end;
                }
            }
            unit if unit == separator => {
                parts.push(&input[begin..index]);
                begin = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    parts.push(&input[begin..]);
    parts
}
