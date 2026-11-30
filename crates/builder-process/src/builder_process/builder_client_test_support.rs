//! Test support for the builder client: a stand-in builder (a `/bin/sh` script speaking the JSON lines) on fast
//! timings, and its client's log lines, which a test waits on (never a sleep).

use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::{BuilderClient, BuilderClientOptions, BuilderClientTimings};

/// The bound for short client test waits and timings.
pub(super) const LIMIT: Duration = Duration::from_secs(10);

/// A hang guard far above load for a real child's event: the event remains the wait, and the bound fails a stuck wait.
pub(super) const HANG: Duration = Duration::from_secs(600);

/// A builder that says `ready`, answers `ensure` with a `freshness` push and `ready` for `/x/r`, `sync` with a
/// `LockUnavailableError`, anything else with `ok`, and exits when its stdin closes.
pub(super) const ANSWERING: &str = r#"printf '{"op":"ready","pid":%s}\n' $$
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -e 's/.*"id":\([0-9]*\).*/\1/')
  case "$line" in
    *'"op":"ensure"'*) printf '{"op":"freshness","state":{"root":"/x/r","watching":true,"degradedReason":null,"recovering":false,"pendingFiles":[]}}\n{"id":%s,"ok":true,"result":{"kind":"ready","root":"/x/r"}}\n' "$id";;
    *'"op":"sync"'*) printf '{"id":%s,"ok":false,"error":"held elsewhere","errorName":"LockUnavailableError"}\n' "$id";;
    *) printf '{"id":%s,"ok":true}\n' "$id";;
  esac
done"#;

/// The client's log lines.
#[derive(Default)]
pub(super) struct Logged {
    lines: Mutex<Vec<String>>,
    added: Condvar,
}

impl Logged {
    /// How many lines so far contain `text`.
    pub(super) fn count(&self, text: &str) -> usize {
        self.lines.lock().unwrap().iter().filter(|l| l.contains(text)).count()
    }

    /// Waits until `count` lines contain `text`, at most `LIMIT`; whether they did.
    pub(super) fn wait_for(&self, text: &str, count: usize) -> bool {
        let deadline = Instant::now() + LIMIT;
        let mut lines = self.lines.lock().unwrap();
        while lines.iter().filter(|l| l.contains(text)).count() < count {
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            lines = self.added.wait_timeout(lines, deadline - now).unwrap().0;
        }
        true
    }
}

/// Options running `script` under `/bin/sh` on fast timings (restarts after 1 to 5 ms, waits bounded by `LIMIT`),
/// with the log recorded.
pub(super) fn script(script: &str) -> (BuilderClientOptions, Arc<Logged>) {
    let logged = Arc::new(Logged::default());
    let sink = logged.clone();
    let options = BuilderClientOptions {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script.into()],
        envs: Vec::new(),
        timings: BuilderClientTimings {
            restart_min: Duration::from_millis(1),
            restart_max: Duration::from_millis(5),
            stable_run: LIMIT,
            up_wait: LIMIT,
            ensure_timeout: LIMIT,
            stop_wait: LIMIT,
        },
        log: Arc::new(move |line: &str| {
            sink.lines.lock().unwrap().push(line.to_string());
            sink.added.notify_all();
        }),
    };
    (options, logged)
}

/// A builder answering the first request with `answer` (its id is 1).
pub(super) fn answering(answer: &str) -> BuilderClient {
    let body = format!(r#"printf '{{"op":"ready","pid":1}}\n'; read -r line; printf '%s\n' '{answer}'; read -r line"#);
    BuilderClient::start(script(&body).0)
}
