//! Join the literal path segments of a Vapor route or group.

pub(super) fn vapor_route_arguments(prefix: &str, args: &str, unlabeled_only: bool) -> String {
    let text = if unlabeled_only {
        args.split(',')
            .filter(|arg| {
                regex::Regex::new(r#"^\s*"[^"]*"\s*$"#).is_ok_and(|pattern| pattern.is_match(arg))
            })
            .collect::<Vec<_>>()
            .join(",")
    } else {
        args.to_string()
    };
    let mut path = prefix.to_string();
    if let Ok(pattern) = regex::Regex::new(r#""([^"]*)""#) {
        for segment in pattern.captures_iter(&text) {
            path.push('/');
            path.push_str(&segment[1]);
        }
    }
    path
}
