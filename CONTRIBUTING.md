# Contributing to Ting

Thank you for your interest in Ting. This document says how to report a problem, where a fix belongs, and how
the code is built, tested and written.

The short version: **issues are welcome.** Ting is released under the MIT License ([`LICENSE`](LICENSE)). Open an
issue before you write code for a pull request.

---

## Issues: tell us what you saw

The most useful report is a wrong answer. Ting is checked against CodeGraph answer for answer, and against
labelled examples of hard cases ([`docs/SCORECARD.md`](docs/SCORECARD.md)). A case where Ting and CodeGraph differ,
or where Ting is simply wrong about your code, is what that scorecard is built from.

A good issue includes:

- the command or MCP tool and its arguments;
- what Ting answered and what you expected;
- the smallest piece of code that shows it, and its language;
- `ccting --version` (it prints the version and the commit the binary was built from), how you installed it, and
  your platform.

A missed or wrong call edge is worth reporting even when `ccting suspects` already lists it.

---

## Where a fix belongs

Not every fix belongs in this repository.

| The problem is in | The fix goes to |
|---|---|
| The parsing kernel, `kernel/` | The CodeGraph repository it is copied from, in `codegraph-kernel/`. [`docs/KERNEL.md`](docs/KERNEL.md) names that repository and the commit; this copy is used unchanged |
| A vendored grammar under `kernel/grammars/` or `kernel-grammars/grammars/` | That grammar's own repository. `kernel-grammars/grammars/SOURCES` names each one and the commit it was taken at |
| Moot's PersistenceKit, QueueKit or CorpusKit | The Moot library repositories |
| Everything under `crates/` | Here |

---

## Build and test

You need a recent stable Rust toolchain, a C compiler, `make`, `git` and, for `make lines`, `python3`. Everything
goes through `make`:

| Purpose | Command |
|---|---|
| Type-check the whole workspace | `make check` |
| Type-check one crate | `make check DIR=crates/<crate>` |
| Format | `make fmt` |
| One crate's unit tests | `make test-one DIR=crates/<crate>` |
| One module's unit tests | `make test-one DIR=crates/<crate>/src/<module>` |
| One test by name | add `CARGO_TEST_ARGS=<name>` |
| One crate's integration tests | `make test-one DIR=crates/<crate> GROUP=integration` |
| One integration target | `make test-one DIR=crates/<crate>/tests/<target> GROUP=integration` |
| One crate's validation tests (release build) | `make test-one DIR=crates/<crate> GROUP=validation` |
| Every crate in a group | `make test-group GROUP=integration` |
| A debug binary | `make bin` |
| The release binary | `make bin-release` |
| Files over the size guideline | `make lines DIR=crates/<crate>` |

Every dependency is public; Moot's Kits come from Moot's public SDK release by git tag. The README's
[Build from source](README.md#build-from-source) section has the details. The binary these targets build is
`ccting`; its crate is `crates/tessera`, the engine's internal name.

### Three kinds of test

- **Unit** tests sit beside the code they test and run in milliseconds. A unit test is expected to touch no git,
  file system, process, clock or network; one that does belongs in the integration group.
- **Integration** tests exercise pieces working together: a library's `integration` modules and the test targets
  in a crate's `tests/` folder. Tests that cross crates live in `crates/tessera/tests/`.
- **Validation** tests run in release, from a crate's `tests/validation` target.

A test proves that the code produces an outcome. It never measures how fast.

---

## How the code is written

Ting's own code, everything under `crates/`, follows a small-files rule
([`docs/CHARTER-small-code-files-2026-10-30.md`](docs/CHARTER-small-code-files-2026-10-30.md)):

- **One public symbol per file.** A file holds one public function, type or trait and the private helpers only it
  uses. A type's methods each get their own file. The file is named after its symbol in snake_case.
- **One objective per file,** with about 150 lines of code as the rough ceiling. Comments, blank lines and test
  files do not count. `make lines` prints the files over it.
- **A sibling test file** for each source file: `open_database.rs` has `open_database_tests.rs`.
- **`mod.rs` and `lib.rs` are bridges.** They declare a folder's files and re-export its public symbols.
- **A crate depends only on crates below it.** A new dependency upward is a design question; raise it in an issue.
- **A function lives at the lowest level that covers all its callers.** When a second crate needs it, it moves to
  a shared crate instead of being copied.

Two more things reviewers look for:

- **Comments say what the code does now** and why a non-obvious choice was made. No history, and no promise the
  code does not keep.
- **Output text is behaviour.** Ting prints the same messages as CodeGraph so that the two can be compared.
  Changing the wording of a message, a help text or a tool answer is a behaviour change; say so in the pull
  request.

The kernel under `kernel/` and the vendored grammars are not Ting's code and are not edited here.

---

## Pull requests

Keep a change focused, include the tests that prove it, and describe what it does and why. Run `make check`,
`make fmt` and the tests of the crates you touched before you open it.

Releases are cut from a `v<major>.<minor>.<patch>` tag by `.github/workflows/release.yml`, which builds the six
archives, signs `checksums.txt` and publishes them. A pull request does not need to touch it.

---

## Reporting security issues

**Do not report a security problem in a public issue.** Use GitHub's "Report a vulnerability" form under this
repository's Security tab, or email <security@codedaptive.com>. [`SECURITY.md`](SECURITY.md) has the full policy.

---

## A note on conduct

Engage in good faith, assume good faith in others, and keep discussion focused on the work.
