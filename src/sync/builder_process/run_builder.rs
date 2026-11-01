//! `run_builder`: the index builder process (SPEC item 9; the fork's `src/extensions/host/builder/main.ts`).

use std::io::{Read, Write};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Instant;

use super::line_sender::line_sender;
use super::process_event::ProcessEvent;
use super::read_lines::read_lines;
use super::start_service::start_service;
use super::take_state_lock::take_state_lock;
use super::BuilderProcessOptions;
use crate::sync::{BuilderPush, BuilderService, BuilderToServer};

/// The exit code of a builder that started and shut down (the fork exits 0 on every shutdown).
const EXIT_OK: i32 = 0;
/// The exit code of a builder that could not start: its state folder could not be made or claimed, or its queue
/// could not be opened (the fork's exit 2 for a state dir it cannot use).
const EXIT_NO_START: i32 = 2;

/// Runs the builder of `options.service.state_dir` on JSON lines and returns the process's exit code. The `tessera
/// builder` subcommand calls it with the process's stdin and stdout; the server's `BuilderClient` starts that.
///
/// Claims the state folder first (`builder.pid`, created exclusively: one builder per folder), starts the
/// `BuilderService` (waiting out a dead builder's queue lease), and writes `ready` with this pid. Each line on
/// `stdin` is a `BuilderRequest`, each message the service sends one line on `stdout`. When the server closes the
/// pipe (`stdin` ends, or a line cannot be written) the requests already read are still answered, and only once they
/// all are is the service stopped (`BuilderService::stop` needs it to itself): until then the runner goes on taking
/// queued jobs, which those requests may wait on. All of that, and the job running at the stop, gets
/// `options.exit_grace`, counted from the close; then every hold is released (see `BuilderService::stop`),
/// `builder.pid` is removed, and this returns 0. Should a request still be waiting on its job when the grace is
/// over, this returns 0 without releasing, `builder.pid` left in place: the holds' locks and `builder.pid` name a
/// dead pid once the process exits, and the next builder reclaims them. 2, with the reason logged, when the builder
/// cannot start (no `ready` is written then).
pub fn run_builder<R, W>(stdin: R, stdout: W, options: BuilderProcessOptions) -> i32
where
    R: Read + Send + 'static,
    W: Write + Send + 'static,
{
    let log = options.service.log.clone();
    let state_dir = options.service.state_dir.clone();
    if let Err(e) = std::fs::create_dir_all(&state_dir) {
        log(&format!("cannot make the state folder {}: {e}", state_dir.display()));
        return EXIT_NO_START;
    }
    let lock = match take_state_lock(&state_dir) {
        Ok(lock) => lock,
        Err(why) => {
            log(&why);
            return EXIT_NO_START;
        }
    };
    let (events, heard) = mpsc::channel();
    let mut service_options = options.service;
    service_options.send = line_sender(stdout, events.clone());
    let send = service_options.send.clone();
    let start = || BuilderService::start(service_options.clone());
    let service = match start_service(start, std::thread::sleep, options.queue_busy_wait, options.queue_retry) {
        Ok(service) => Arc::new(service),
        Err(e) => {
            log(&format!("cannot start the index builder: {e}"));
            return EXIT_NO_START;
        }
    };
    send(&BuilderToServer::Push(BuilderPush::Ready { pid: std::process::id() }));
    let reader = std::thread::Builder::new().name("tessera-builder-stdin".into()).spawn(move || read_lines(stdin, &events));
    if let Err(e) = reader {
        log(&format!("cannot read the server's requests: {e}"));
        return EXIT_NO_START;
    }

    let (lines, inbox) = mpsc::channel();
    let (served, serving_done) = mpsc::channel();
    let serving = service.clone();
    std::thread::spawn(move || {
        serving.serve(inbox);
        drop(serving);
        let _ = served.send(());
    });
    for event in heard.iter() {
        let ProcessEvent::Line(line) = event else { break };
        if lines.send(line).is_err() {
            break;
        }
    }
    drop(lines);

    let closed = Instant::now();
    if serving_done.recv_timeout(options.exit_grace).is_err() {
        log("a request still waits on its job past the exit grace: exiting with its holds taken");
        // builder.pid stays too, naming this process until it exits: a new builder must not start on this folder
        // while the job still runs here, and once the process is gone the lock is stale and taken over.
        std::mem::forget(lock);
        return EXIT_OK;
    }
    if let Ok(mut service) = Arc::try_unwrap(service) {
        service.stop(options.exit_grace.saturating_sub(closed.elapsed()));
    }
    drop(lock);
    EXIT_OK
}
