//! Helpers for the store's measurement tests (`measurement` and `search_terms_measurement` use them): the fixed
//! `Sequence` the data comes from, node ids and file paths drawn from it, and `Spent`, the wall time, CPU time and
//! instructions retired of one phase.
//!
//! Uses `unsafe` in four blocks, for the process's CPU time (`getrusage`, unix only) and instructions retired
//! (`proc_pid_rusage`, macOS only): std reads neither, and wall time alone cannot judge a change on a shared machine.
//! Where the platform has no reader, CPU time and instructions read zero.

use std::time::{Duration, Instant};

/// xorshift64*: a fixed, dependency-free sequence, so every run measures the same data.
pub(crate) struct Sequence(pub(crate) u64);

impl Sequence {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Node `i`'s id: 64 hex digits, the shape of the fork's SHA-256 node ids.
pub(crate) fn id(i: usize) -> String {
    let mut s = Sequence(i as u64 * 0x9E37_79B9_7F4A_7C15 + 1);
    format!(
        "{:016x}{:016x}{:016x}{:016x}",
        s.next(),
        s.next(),
        s.next(),
        s.next()
    )
}

pub(crate) fn file_path(f: usize) -> String {
    format!("src/module_{:03}/file_{f:05}.rs", f % 200)
}

/// User plus system CPU time of this process so far (unix; zero elsewhere). Run with `--test-threads=1`, so it is
/// this test's. The machine the measurement runs on is shared, so wall time swings with its load.
#[cfg(unix)]
pub(crate) fn cpu() -> Duration {
    // SAFETY: `getrusage` only writes the struct it is given, which is zeroed and owned here.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    let seconds = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1_000);
    seconds(usage.ru_utime) + seconds(usage.ru_stime)
}

/// Zero: std has no process CPU time and `getrusage` is unix-only. The measurements are `#[ignore]`d validation
/// runs whose wall time still means something here; their CPU and instruction columns read zero.
#[cfg(not(unix))]
pub(crate) fn cpu() -> Duration {
    Duration::ZERO
}

/// Instructions this process has retired so far (macOS; 0 elsewhere). Load on the machine barely moves it, so it
/// is the number a change is judged by; CPU time moves by 10 to 20 percent with the machine's load.
#[cfg(target_os = "macos")]
pub(crate) fn instructions() -> u64 {
    // SAFETY: `proc_pid_rusage` only writes the struct it is given, which is zeroed and owned here.
    let mut info: libc::rusage_info_v4 = unsafe { std::mem::zeroed() };
    let buffer = (&mut info as *mut libc::rusage_info_v4).cast::<libc::rusage_info_t>();
    let done =
        unsafe { libc::proc_pid_rusage(std::process::id() as i32, libc::RUSAGE_INFO_V4, buffer) };
    if done == 0 {
        info.ri_instructions
    } else {
        0
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn instructions() -> u64 {
    0
}

/// Wall time, CPU time and instructions of one phase.
#[derive(Clone, Copy, Default)]
pub(crate) struct Spent {
    pub(crate) wall: Duration,
    pub(crate) cpu: Duration,
    pub(crate) instructions: u64,
}

impl Spent {
    /// Time `work`.
    pub(crate) fn of<T>(work: impl FnOnce() -> T) -> (T, Spent) {
        let (wall, cpu_before, instructions_before) = (Instant::now(), cpu(), instructions());
        let value = work();
        let spent = Spent {
            wall: wall.elapsed(),
            cpu: cpu() - cpu_before,
            instructions: instructions() - instructions_before,
        };
        (value, spent)
    }

    pub(crate) fn add(self, other: Spent) -> Spent {
        Spent {
            wall: self.wall + other.wall,
            cpu: self.cpu + other.cpu,
            instructions: self.instructions + other.instructions,
        }
    }

    /// Per operation: `wall … ms, cpu … ms, … M instructions /op (n ops)`.
    pub(crate) fn per_op_ms(self, ops: usize) -> String {
        format!(
            "wall {:.2} ms, cpu {:.2} ms, {:.2} M instructions /op ({ops} ops)",
            self.wall.as_secs_f64() * 1e3 / ops as f64,
            self.cpu.as_secs_f64() * 1e3 / ops as f64,
            self.instructions as f64 / 1e6 / ops as f64
        )
    }

    /// The whole phase: `wall … s, cpu … s, … G instructions`.
    pub(crate) fn total(self) -> String {
        format!(
            "wall {:.2} s, cpu {:.2} s, {:.2} G instructions",
            self.wall.as_secs_f64(),
            self.cpu.as_secs_f64(),
            self.instructions as f64 / 1e9
        )
    }
}
