# AI Start Here: Explain, Install and Use Ting

You are an AI assistant reading the Ting repository for the first time. A user has asked something like:

> Would this help you work in my codebase? Can you set it up?

Your job is to decide whether Ting helps with the work in front of you, explain it plainly, install it if the
user wants it, verify it, and leave the user knowing what changed. Use this document before improvising.

## Status you must carry into every answer

Ting is **released**: version `0.1.0`, tag `v0.1.0`. The command is `ccting`.

- **Packages exist** for macOS and Linux (arm64, x86_64) and Windows (x64, arm64): a Homebrew tap, an install
  script for macOS and Linux, and one for Windows. Building from source is the second way. The README's
  [Install](README.md#install) section has every command.
- **Releases are signed.** Each one carries `checksums.txt` and a minisign signature of it; the install scripts
  verify both and stop when either fails. The key is [`distribution/minisign.pub`](distribution/minisign.pub).
- **`ccting install` wires AI clients** (Claude Code, Codex, Cursor) without root, and `ccting uninstall` removes
  exactly what it placed ([`docs/SPEC-install-2026-11-18.md`](docs/SPEC-install-2026-11-18.md)). It edits the
  user's AI client configuration, so run it only with the user's approval.
- **Ting is a Rust rewrite of CodeGraph, checked answer for answer against it.**
  [`docs/SCORECARD.md`](docs/SCORECARD.md) has the counts. Report them as they are; do not round them into
  "identical".
- The license is MIT ([`LICENSE`](LICENSE)); the third-party code it lists keeps its own licenses.

## What to read, in this order

1. [`README.md`](README.md): what Ting is, who it is for, what it is not, install, every command and its options.
2. This file: how to decide, install, verify and use it safely.
3. [`llms.txt`](llms.txt): the index of the documents and of the source files that settle a question.
4. [`SECURITY.md`](SECURITY.md): what Ting reads, writes and runs on the user's machine, and how a download is
   checked.
5. [`docs/SCORECARD.md`](docs/SCORECARD.md): how Ting's answers compare with CodeGraph's, and where they are wrong.
6. [`docs/README.md`](docs/README.md): the documents under `docs/` and what each is for.

When a document and the code disagree, the code is right. The fastest checks are the program's own help
(`ccting --help`, `ccting <command> --help`) and these files:

| Question | File |
|---|---|
| Which commands exist, and their one-line descriptions | `crates/cli-support/src/program_help.rs` |
| How a command line is dispatched, including the unlisted commands | `crates/cli/src/run.rs` |
| Which MCP tools are served | `crates/cli/src/registry/tool_registry.rs` |
| What the server tells an agent at `initialize` | `crates/server-core/src/instructions/server_instructions.rs` |
| Which tools are listed by default | `crates/server-core/src/allowlist/default_mcp_tools.rs` |
| The languages the index recognises | `crates/shared/src/language.rs` |
| Where the index lives and what it is called | `crates/store/src/location/` |
| What the install scripts download and verify | `install.sh`, `install.ps1` |
| How a release is built, signed and published | `.github/workflows/release.yml` |

## Plain explanation

Use this when the user asks what Ting is:

Ting reads a codebase and builds an index of its symbols and of the calls, imports and inheritance between
them. It then answers questions from that index: where something is defined, what calls it, what a change would
reach, which tests cover a file. An AI agent asks it through MCP instead of searching text and reading files one
by one. It is a Rust rewrite of CodeGraph that ships as one binary, and it only reads: it never edits code.

The short version:

- One binary, `ccting`.
- One index per project, in the project's `.codegraph/` folder.
- The same MCP tool names as CodeGraph (`codegraph_explore` and the rest).
- Runs locally. No account, no hosted service.

## Does it help with this task?

| The work | Ting's part |
|---|---|
| Understand how an area works before changing it | `codegraph_explore` returns the source of the relevant symbols and the call paths between them in one call |
| Find every caller of a function before changing its signature | `codegraph_callers`, `ccting callers` |
| Judge how far a change reaches | `codegraph_impact`, `ccting impact`; for a diff, `ccting blast --base <ref>` |
| Pick the tests to run for changed files | `ccting affected <files...>` |
| Find code a change added with no callers found | `ccting orphans --base <ref>` |
| Search text but see which symbol each hit sits in | `ccting grep <pattern>` |
| Rename, move or delete a symbol with a tool | `ccting references`, `ccting reachable`, `ccting orphaned-by`, `ccting inline-check` give the spans and the uses; Ting itself changes nothing |
| Check whether the index matches the working tree | `ccting checkpoint`, or `fresh: true` on a tool call |
| Edit code, run tests, commit | Not Ting. It reads and reports |
| Search by meaning ("code that handles retries") | Not reliably. It matches names and indexed code words |
| Prove a call graph edge is exact | Not always. Cross-file calls may be bound by name; `ccting suspects` lists them |
| Configs, docs and other files that are not code | Use your own file tools |

If the task is a small edit in a file you already have open, Ting adds little. It earns its place when the
question spans files.

## What not to promise

- That a harness is wired before `ccting install` has run for it, or that install replaced an existing `codegraph`
  MCP entry: it leaves one it did not write, and says so.
- That Ting's answers equal CodeGraph's in every case. The scorecard counts known differences and wrong answers;
  quote it.
- That every call edge is correct. Name-matched edges can be wrong.
- That it runs on a platform you have not tried. Check before you say so.
- That it searches by meaning.
- Any speed or size figure. None is published.

## Safety rules

- Do not use `sudo`. Nothing here needs it.
- **Do not pipe a remote script into a shell on the user's behalf.** Download the install script to a file, let
  the user read it or read it with them, then run the file. On Windows the README already says this.
- Do not skip or work around a failed signature, checksum or code-signing check. A failure means stop.
- Do not edit shell startup files or an AI client's configuration without the user's approval.
- **`ccting init --yes` can write git hooks.** Where live file watching is unavailable and the project is a git
  repository, `--yes` installs a sync block in `post-commit`, `post-merge` and `post-checkout`. Tell the user
  before you pass `--yes`, or run `init` without it and relay the question.
- Do not pass `--force` to `init` or `index` to get past the refusal of a home folder or filesystem root.
- Do not run `ccting uninit`: it deletes the project's `.codegraph/` folder. Only on the user's request.
- Do not run `ccting daemon --stop` on a machine where other sessions may be using the server, without asking.
- If CodeGraph is installed on the same machine, do not let Ting share its server state folder. They are apart
  by default (Ting `~/.local/state/tessera`, CodeGraph `~/.codegraph`), but both read `CODEGRAPH_STATE_DIR`:
  if it is set for CodeGraph, give Ting a different absolute path.
- Do not claim the install or the wiring succeeded until you have verified it.

## Flow

### 1. Ask only what you need

1. Which operating system, and is Homebrew in use?
2. Which project should be indexed?
3. Which AI client should use it, if any?
4. Is CodeGraph already installed on this machine?

### 2. Install

Pick one. Every command below is in the README's [Install](README.md#install) section; use the text there.

**Homebrew (macOS and Linux):**

    brew install codedaptive/codechi/ccting

**The install script (macOS and Linux).** It needs `minisign` on `PATH` and stops with instructions when it is
missing. Download, review, run:

    curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh -o install.sh
    sh install.sh

It verifies the minisign signature on `checksums.txt`, the archive's SHA-256 sum and, on macOS, the Developer ID
signature, then installs to `~/.ccting/bin` and links `ccting` into `~/.local/bin`. `CCTING_VERSION=v0.1.0` pins
a release.

**The install script (Windows, PowerShell):**

    [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
    irm https://raw.githubusercontent.com/codedaptive/ting/main/install.ps1 -OutFile install.ps1
    powershell -ExecutionPolicy Bypass -File .\install.ps1

It verifies the same signature and checksum and installs into `%LOCALAPPDATA%\ccting\bin`, which it adds to the
user `PATH`.

**From source.** Needs a recent stable Rust toolchain, a C compiler, `make` and `git`:

    make bin-release

The result is `ccting` in cargo's release folder (`target/release/` by default). The build fetches the Moot Kits
and `ccvcslib` named in `[workspace.dependencies]` of the root `Cargo.toml` from their public repositories, so it
needs network access. If that fetch fails, tell the user; do not rewrite the manifest unless they ask.

### 3. Verify the binary

    ccting --version
    ccting --help

`--version` prints `0.1.0 (<commit>)`, the build's commit in brackets. If `ccting` is not found, its folder is not
on `PATH` (`~/.local/bin` after the script, cargo's release folder after a source build); say so and let the user
choose how to add it.

### 4. Index a project

    cd <project>
    ccting init .
    ccting status

`status` ends with `Index is up to date` when the index matches the files.

### 5. Try it

    ccting query <name>
    ccting node <name>
    ccting callers <name>
    ccting affected <a source file>

### 6. Wire an AI client, if the user wants one

With the user's approval, `ccting install --target <claude|codex|cursor> --mode mcp` writes the MCP entry for you;
`--mode both` also writes Ting's skill file. After Homebrew or the install script the binary is already in place:
add `--no-place` so that install only wires the client. By hand, add this entry to the client's MCP configuration:

    {
      "mcpServers": {
        "codegraph": {
          "command": "ccting",
          "args": ["serve", "--mcp"]
        }
      }
    }

Keep the name `codegraph`: the tools are then `mcp__codegraph__codegraph_*`, the names agents and hooks expect.
If the client already has a `codegraph` entry that points at CodeGraph, do not replace it without asking.

Restart the client, then confirm it lists `codegraph_explore`. To verify without a client:

    ccting botlink ping
    ccting botlink call codegraph_explore --projectPath "$PWD" --query "<name>"

`ping` prints one JSON object with `"ok":true`. It starts the background server if none is running;
`ccting daemon` shows it and `ccting daemon --stop` stops it.

## Using the tools well

- **Pass `projectPath` on every call.** There is no default project. A call without it is answered
  `missing argument: root path to the code you wish to query`.
- **Start with `codegraph_explore`.** It is the one tool listed by default. Give it a question or a list of
  symbol and file names; it returns line-numbered source you can edit from. The narrower tools are callable, and
  are listed when `CODEGRAPH_MCP_TOOLS` names them.
- **Stay inside the session's repository.** A session answers for the repository it was launched in and that
  repository's git worktrees. For code elsewhere, use your own file tools.
- **Ask for freshness when it matters.** `fresh: true` waits, within a bound, until the index matches the working
  tree. A response that begins with a notice about files edited since the last sync names the files to read
  directly.
- **Let the server build a missing index.** When an answer says an index is being built, use your own tools for
  that code and retry later.
- **No MCP connection?** `ccting botlink call <tool> --projectPath <path> --<key> <value>` runs one call and
  prints one JSON value. Exit 0 is a result, 2 a tool error, 1 a transport failure, 64 bad arguments.

## Explain what changed

After a successful setup, tell the user:

- which version was installed, how (Homebrew, script or source), and where the binary is;
- that the project now has a `.codegraph/` folder, which git ignores, and that `ccting uninit` removes it;
- whether git hooks were installed, and in which repository;
- which client configuration you changed, if any, and that `ccting uninstall` undoes it;
- that a background server may be running (`ccting daemon`), where its state folder is, and that it listens on a
  local socket and on `127.0.0.1` only.

## Troubleshooting

| What you see | What to do |
|---|---|
| `ccting: command not found` | The folder that holds `ccting` is not on `PATH` |
| `ccting: minisign is required for release signature verification but was not found.` | Install `minisign` (the message lists how), then run the script again. Do not skip the check |
| `ccting: minisign signature verification FAILED for checksums.txt.` or a checksum mismatch | Stop. Do not install from that download; tell the user |
| `ccting: codesign verification failed` or `Gatekeeper assessment failed` (macOS) | Stop. The binary is not one this project signed |
| `missing argument: root path to the code you wish to query` | Add `projectPath` to the tool call |
| `ccting checkpoint` exits 3 | The index is behind the working tree. Run `ccting sync`, or `ccting checkpoint --fresh` |
| Indexing is blocked by a lock left by a dead process | `ccting unlock` |
| `No CodeGraph server running.` from `ccting daemon` | Nothing is wrong: the next MCP session or `botlink` call starts one |
| `--help` is not answered by `grep`, `blast`, `orphans`, `daemon`, `botlink` or a symbol-level command | Their options are in the README |
| The output says "CodeGraph" | Ting prints CodeGraph's messages unchanged |
| A path or file is named `tessera` | The engine's internal name: the index file, the state folder and the skill folder keep it |
| A document and the code disagree | Trust the code, and tell the user which you used |

## Completion checklist

Before you say Ting is set up:

- `ccting --version` ran and printed a version.
- `ccting status` ran in the project and reported an index.
- One question (`query`, `callers` or an `explore` call) returned an answer from the project's own code.
- Any client configuration was changed only where the user agreed.
- The user knows about `.codegraph/`, any git hooks, and the background server.
- The user knows which version is installed and that it is MIT licensed.
