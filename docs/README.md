# Ting Documentation

These documents describe Ting, released at version `0.1.0`. The command is `ccting`. Where a document and the code
disagree, the code is right.

This folder holds the documents behind the product. The top-level files answer the first questions a reader
arrives with; the files here go one level deeper.

## How to find what you want

**You are new and want to know what this is.**
Start with the [`README`](../README.md): what Ting is, who it is for, what it is not, how to install it, a first
run, and every command.

**You are an AI deciding whether Ting helps, or setting it up for someone.**
Read [`AI_START_HERE.md`](../AI_START_HERE.md), then [`llms.txt`](../llms.txt).

**You want to install it.**
The README's [Install](../README.md#install) section: the Homebrew tap, the install scripts for macOS, Linux and
Windows, and building from source. [`SPEC-install-2026-11-18.md`](SPEC-install-2026-11-18.md) is the specification
of `ccting install` and `ccting uninstall`, which wire Ting into an agent harness and remove what that placed.

**You want to know how Ting's answers compare with CodeGraph's.**
[`SCORECARD.md`](SCORECARD.md) holds two scorecards, kept apart: parity with CodeGraph on the core answers, and
correct answers against labelled examples of hard cases. It names the commit measured, the CodeGraph build
compared, and where each wrong answer went.

**You want to know what Ting does on your machine, or to check a download.**
[`SECURITY.md`](../SECURITY.md) lists what it reads, writes and runs, where it listens, how a release is signed and
verified, and how to report a problem.

**You want to know how the server behaves.**
[`SPEC-codegraph-server-2026-10-30.md`](SPEC-codegraph-server-2026-10-30.md) is the specification the MCP server
is written to: one server per machine, the required `projectPath`, the repository a session answers for, focus,
the transports, the builder and its queue, worktree indexes, and daily maintenance.

**You want to know where the parser comes from and what license it carries.**
[`KERNEL.md`](KERNEL.md) records the provenance of `kernel/`, the repository and commit it was taken at, how it is
compiled here, and its MIT license. [`LICENSE`](../LICENSE) lists every third-party notice.

**You want to change the code.**
[`CONTRIBUTING.md`](../CONTRIBUTING.md) says how to build and test and where a fix belongs.
[`CHARTER-small-code-files-2026-10-30.md`](CHARTER-small-code-files-2026-10-30.md) is the rule every file under
`crates/` is written to: one public symbol per file, one objective per file. [`lanes/`](lanes/) has one note for
each area of the code (extract, resolve, server, store, sync, tools): its purpose, its files and how they fit.

**You want to know what changed.**
[`CHANGELOG.md`](../CHANGELOG.md).

**You want to know what Ting set out to be, and why a specification says what it says.**
[`MISSION-tessera-2026-10-30.md`](MISSION-tessera-2026-10-30.md) says what Ting is, what it must match and when it
is done. [`adr/`](adr/README.md) holds one record for each change to the specifications: the date, what changed and
why. The records are history. The specifications say what Ting must do.

**You maintain the build.**
[`MOOT-KIT-ISSUES.md`](MOOT-KIT-ISSUES.md) lists the problems in Moot's Kits that Ting works around, and the
release each was last checked against. [`SPEC-slop-receipt-2026-11-02.md`](SPEC-slop-receipt-2026-11-02.md) is the
specification of the slop receipt.

## A note on names

The product is Ting and its command is `ccting`. `tessera` is the engine's internal name. It remains in the name of
the binary's crate (`crates/tessera`), in three on-disk names (the index file `tessera.db`, the state folder
`~/.local/state/tessera` and the skill folder `skills/tessera/`), and in the file names and text of the dated
documents and decision records, which are kept as they were written.

## The source at a glance

Ting is one Cargo workspace. Each folder under `crates/` is a crate with its own `src/` and, where it has
them, `tests/`. A crate depends only on crates below it.

| Area | Crates | What they do |
|---|---|---|
| The binary | `tessera`, `cli` | `tessera` builds the `ccting` binary and is its `main`; `cli` turns a command line into an exit code and holds the MCP tool registry |
| Commands | `cli-index`, `cli-nav`, `cli-host`, `cli-botlink`, `cli-support` | Index maintenance, `status`, `unlock` and `version`; navigation, `explore`, `context`, `affected` and `checkpoint`; server startup, hooks, `project`, `install` and the command forms of the `grep`, `blast`, `orphans`, `suspects` and symbol-level tools; `botlink`; help text and terminal output |
| Server | `server-core`, `server-host`, `host-lock` | The MCP protocol, sessions, the repository anchor, focus and the tool allowlist; the machine server, its socket and loopback HTTP transports and its proxy; lock files |
| Tools | `tool-explore`, `tool-nav`, `tool-node`, `tool-grep`, `tool-status`, `tool-blast`, `tool-orphans`, `tool-suspects`, `tool-symbol`, `tool-changed`, `tool-parse-check`, `tool-support` | One crate per MCP tool or tool group, and what they share |
| Graph and search | `graph`, `search`, `fts-tokens`, `name-segments` | Graph queries; symbol search; the tokenising both rely on |
| Storage | `store` | The index database, on PersistenceKit: its format, reads and writes, and where the index file is |
| Building the index | `index`, `builder`, `builder-process`, `watcher`, `watch-sync`, `repo-state`, `vcs` | Cold builds and incremental sync; the builder service, its queue and its process; file watching; what changed in a working copy; `vcs`, over ccvcslib, runs git while Ting runs |
| Resolution | `resolve`, `resolve-base`, `strip-comments` | Linking calls, imports and inheritance to their definitions, with per-language strategies |
| Extraction | `extract`, `extract-base`, `extract-preparse`, `extract-arkts`, `extract-cfml`, `extract-erlang`, `extract-nix`, `extract-objc`, `extract-pascal`, `extract-solidity`, `extract-terraform`, `source-files` | Turning a source file into symbols and references; file discovery and language detection |
| Parsing | `kernel` | Mounts the parsing kernel in `kernel/` ([`KERNEL.md`](KERNEL.md)) |
| Shared | `shared` | The data model and path helpers every crate uses |

Outside `crates/`:

| Path | What |
|---|---|
| `kernel/` | CodeGraph's parsing kernel, copied unchanged from the commit [`KERNEL.md`](KERNEL.md) records, with the grammars it vendors |
| `kernel-grammars/` | A crate that compiles the vendored grammars as C: the kernel's and those of the languages the kernel lacks |
| `install.sh`, `install.ps1` | The install scripts for macOS and Linux, and for Windows |
| `distribution/` | The release key (`minisign.pub`) and the macOS signing helper |
| `.github/workflows/release.yml` | Builds, signs and publishes a release from a version tag |
| `Makefile`, `scripts/` | The build and test entry points ([`CONTRIBUTING.md`](../CONTRIBUTING.md)) |

Integration tests that cross crates live in `crates/tessera/tests/`.

## Conventions

Specifications and charters carry the date they were written in their file name (`-YYYY-MM-DD`). A specification
says what Ting must do; it is not a statement that the code already does it. The README and the changelog say
what is built.
