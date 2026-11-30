//! `go_signature_arity`: a Go signature's parameter and result counts (fork 4fdda779,
//! callback-synthesizer.ts:976-984, `goSignatureArity`).

use super::go_signature_parts::go_signature_parts;

/// How many parameters and results a Go signature has, as `params/results`:
/// `(ctx context.Context, keys ...string) (int, error)` is `2/2`, and a grouped `a, b int` is two parameters.
/// `None` when the signature doesn't read (`go_signature_parts`).
pub(crate) fn go_signature_arity(signature: Option<&str>) -> Option<String> {
    go_signature_parts(signature).map(|(params, results)| format!("{}/{}", params.len(), results.len()))
}
