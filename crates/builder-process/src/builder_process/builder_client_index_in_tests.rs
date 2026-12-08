use super::builder_client_test_support::{assert_sends_folder, script};
use super::BuilderClient;

/// A builder that, for each request, pushes a `freshness` for the root `/sent/<quiet>` and then answers the request
/// with a failure; `<quiet>` is `true` when the request line carries `"quiet":true`, `other` for another `quiet` value
/// and `none` when the line has no `quiet` key.
const SENT_QUIET: &str = r#"printf '{"op":"ready","pid":1}\n'
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
  case "$line" in
    *'"quiet":true'*) sent=true;;
    *'"quiet":'*) sent=other;;
    *) sent=none;;
  esac
  printf '{"op":"freshness","state":{"root":"/sent/%s","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n{"id":%s,"ok":false,"error":"refused","errorName":"Error"}\n' "$sent" "$id"
done"#;

mod integration {
    use super::*;

    #[test]
    fn index_in_sends_its_folder_and_quiet() {
        assert_sends_folder(|client, folder| {
            let _ = client.index_in("/x/r", folder, false);
        });
        for (quiet, expected) in [(true, "true"), (false, "none")] {
            let client = BuilderClient::start(script(SENT_QUIET).0);
            let _ = client.index_in("/x/r", None, quiet);
            let state = client.shared.lock();
            let sent = ["true", "other", "none"]
                .into_iter()
                .find(|sent| state.fresh.contains_key(&(format!("/sent/{sent}"), None)))
                .unwrap_or("nothing");
            assert_eq!(sent, expected, "quiet {quiet}");
        }
    }
}
