<div align="center">

# Ting

### Code intelligence for coding agents, in one binary.

</div>

Ting reads a codebase and answers questions about it: where a symbol is defined, what calls it, what a change
would reach, and which tests cover a file. It builds an index of the code once, keeps it in a `.codegraph/` folder
inside the project, and answers from that index on the command line and as MCP tools.

It is a Rust rewrite of [CodeGraph](https://github.com/colbymchenry/codegraph), checked against it answer for
answer: on the core answers, 0 of 68 differ ([the scorecards](docs/SCORECARD.md)). It is built for coding agents: an agent
asks Ting where it would otherwise search text and read files.

Version 0.1.0 is released, with packages for macOS, Linux and Windows; see [Install](#install).

## Who it is for

- **Coding agents.** An agent that speaks MCP launches `ccting serve --mcp` and asks `codegraph_explore` for the
  source of the symbols a task touches, with the call paths between them. An agent that cannot hold an MCP
  connection runs `ccting botlink`, one process per question.
- **People working beside agents.** Every answer is also a command: `ccting callers`, `ccting impact`,
  `ccting affected` and the rest print the same facts in a terminal or as JSON for a script.
- **Teams that run many working copies of one repository.** A git worktree with no index gets one copied from an
  indexed worktree of the same repository on its first call, so each agent's checkout answers for its own files.

## What it is not

- **Not a writer.** Ting reads and reports. It never changes your code and never commits, stages, checks out or
  moves a ref. Inside a project it writes only its own `.codegraph/` folder, with one exception you choose:
  `ccting init` can add a sync block to the repository's git hooks (see [The index](#the-index)).
- **Not a compiler, linter or test runner.** It reports structure. Whether the code is correct is still the job
  of your compiler, tests and linter.
- **Not semantic search.** `explore` and `query` match names and indexed code words, not meaning.
- **Not exact about every call.** Calls across files are resolved by name where nothing better is known, and an
  ambiguous call can be bound to the wrong definition. `ccting suspects` lists the edges bound that way.
- **Not a hosted service.** Everything runs on your machine. The server listens on a local Unix socket and, for MCP over HTTP, on
  `127.0.0.1` only, never on another interface. Neither has access control beyond the repository a session was
  launched in ([`SECURITY.md`](SECURITY.md)).
- **Not all of CodeGraph.** Ting has no web UI, and no `telemetry` or `upgrade` command.

## Install

The program is `ccting`. Release v0.1.0 is on the [releases page](https://github.com/codedaptive/ting/releases): builds for macOS and Linux
(arm64 and x86_64, `.tar.gz`) and Windows (arm64 and x64, `.zip`), with `checksums.txt` and its minisign
signature, `checksums.txt.minisig`. Install it one of the ways below, or build it from source.

### Homebrew (macOS and Linux)

```bash
brew install codedaptive/codechi/ccting
```

### curl (macOS and Linux)

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh
```

The script picks the build for your OS and architecture, checks its SHA-256 sum and the minisign signature on
`checksums.txt` (it needs `minisign` on your `PATH`), and on macOS checks the Developer ID signature. It installs to
`~/.ccting/bin` and links `ccting` into `~/.local/bin`. It prints the installed version, and tells you how to put
`~/.local/bin` on your `PATH` if it is not there.

| Variable | Effect |
|---|---|
| `CCTING_VERSION` | Release tag to install, for example `v0.1.0` (default: the latest release) |
| `CCTING_INSTALL_DIR` | Where the binary goes (default `~/.ccting/bin`) |
| `CCTING_BIN_DIR` | Where the link goes (default `~/.local/bin`) |

Upgrade by running the command again. Remove with `curl -fsSL .../install.sh | sh -s -- --uninstall` (run
`ccting uninstall` first to remove what `ccting install` wired).

### Windows

Download the script, read it, then run it; do not pipe it into the shell. `-ExecutionPolicy Bypass` applies to this
one run only.

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/ting/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

It verifies `checksums.txt` and its signature, installs into `%LOCALAPPDATA%\ccting\bin` and adds that folder to your
user `PATH`. `-Uninstall` removes both.

Or take the zip by hand: download `ccting-v0.1.0-windows-x64.zip` (or `-arm64`) from the
[releases page](https://github.com/codedaptive/ting/releases), check it against `checksums.txt`, and put the `ccting.exe` it holds on your
`PATH`.

### Build from source

You need a recent stable Rust toolchain, a C compiler (the vendored grammars are compiled as C), `make`, `python3` and
`git`. From a clone of this repository:

```bash
make bin-release
```

This builds `ccting` in cargo's release folder (`target/release/` unless you have set another). Put that folder on
your `PATH`.

At run time Ting calls `git` for projects that are git repositories. `ccting grep` searches with its own
regular-expression engine and needs no other program.

> **The build fetches git dependencies.** The workspace manifest (`Cargo.toml`) takes Moot's PersistenceKit and
> QueueKit from `https://github.com/codedaptive/moot-system` and CorpusKit from `https://github.com/codedaptive/moot-memory`,
> both at Moot's SDK tag `v1.1.8`, and `ccvcslib` from `https://github.com/codedaptive/ccvcslib` at its pinned `tag`.
> Cargo needs network access; every one of them is public. The grammar crate (`kernel-grammars/`) is in this
> repository.

### The name

The program is `ccting`, its one name. Ting writes `ccting` in every command line it prints or installs.

### `ccting install`

Once `ccting` is installed, from a package or a build, `ccting install` sets it up for your user, without root.
A binary under `/opt/homebrew` or `/usr/local` (Homebrew on macOS) stays where it is. One anywhere else is copied to
`~/.local/bin/ccting`, unless a file install did not place is already there, such as the curl installer's link; then
install uses the binary where it is and says so. `--no-place` always leaves it. The full contract is
[`docs/SPEC-install-2026-11-18.md`](docs/SPEC-install-2026-11-18.md).

```bash
ccting install -y   # -y takes every default; from a build: target/release/ccting install -y
```

| Command or option | What it does |
|---|---|
| `ccting install` | Copies the binary to `~/.local/bin/ccting` and offers to wire the agent harnesses it finds |
| `--target <list>` | The harnesses to wire (`claude`, `codex`, `cursor`) instead of the interactive picker |
| `--mode skill\|mcp\|both` | Write Ting's skill file, wire its MCP server, or both |
| `--location local` | Write the skill file into this project instead of the home folder (Claude) |
| `-y` | No prompts: every detected harness, mode both. A run with no terminal does the same |
| `--no-place` | Use the binary where it is instead of copying it; implied when it runs from `/opt/homebrew` or `/usr/local` |
| `ccting uninstall` | Remove exactly what install placed, and nothing else; it asks nothing |

Install never overwrites what it did not write. Where a harness already has an MCP entry named `codegraph` (from
CodeGraph itself), install leaves it, skips the MCP step for that harness and says so. It records each thing it placed
in its state folder, `~/.local/state/tessera` (`$XDG_STATE_HOME` is followed when set), and `uninstall` removes what that record names. It never touches a
project's index or the server's state.

## First run

In a project you want indexed:

```bash
ccting init .                # build the index into .codegraph/
ccting status                # what the index holds, and whether it is current
ccting query greet           # find symbols by name
ccting node greet            # one symbol's source, with who calls it
ccting callers greet         # every caller
ccting affected src/app.py   # the test files that reach a changed file
```

Replace `greet` and `src/app.py` with a symbol and a file of your own. `init` refuses your home folder, a parent
of it, and the filesystem root unless you pass `--force`. It may ask one question, about git hooks; `--yes` skips the question
and takes the default (see [The index](#the-index)).

Ting prints CodeGraph's messages as CodeGraph wrote them, so its output says "CodeGraph" in places
("Initializing CodeGraph", "CodeGraph Status"). That is Ting speaking.

## Languages

The index recognises TypeScript, JavaScript, TSX, JSX, ArkTS, Python, Go, Rust, Java, C, C++, C#, Razor, PHP,
Ruby, Swift, Kotlin, Dart, Svelte, Vue, Astro, Liquid, Pascal, Scala, Lua, Luau, Objective-C, R, Solidity, Nix,
YAML, Twig, XML, `.properties` files, CFML (with CFScript and CFQuery), COBOL, VB.NET, Erlang and Terraform. The
list is CodeGraph's (`crates/shared/src/language.rs`).

## Commands

`ccting --help` lists them. `ccting help <command>` or `ccting <command> --help` prints a command's options,
except for `grep`, `blast`, `orphans`, `daemon` and `botlink`, which do not answer `--help` yet; their
options are given below. Commands that take `-p, --path <path>` look for the index at that project instead of the
working directory. Most accept `-j, --json`.

### Build and maintain the index

| Command | What it does |
|---|---|
| `ccting init [path]` | Create `.codegraph/` and build the first index. `-y, --yes` no prompts; `-f, --force` allow a home folder or root; `-v, --verbose` |
| `ccting index [path]` | Rebuild the whole index from scratch. `-q, --quiet`, `-v, --verbose`, `-f, --force` |
| `ccting sync [path]` | Bring the index up to date with the files changed since the last index. `-q, --quiet` |
| `ccting status [path]` | Files, symbols and edges in the index, and whether it is up to date |
| `ccting checkpoint [path]` | The git state the index reflects (HEAD, a hash of uncommitted changes, files pending). Exit 0 when fresh, 3 when not. `--fresh` syncs first, then reports |
| `ccting unlock [path]` | Remove a stale lock file that is blocking indexing |
| `ccting uninit [path]` | Delete the project's `.codegraph/` folder. `-f, --force` skips the confirmation |

### Ask about the code

| Command | What it answers |
|---|---|
| `ccting explore <query...>` | The source of the relevant symbols and the call paths between them, in one answer. Takes a question or a list of names. `--max-files <number>` |
| `ccting context <task...>` | Context for a task: relevant symbols, relationships and code. `-f, --format markdown\|json`, `-n, --max-nodes <number>`, `--no-code` |
| `ccting query <search>` | Symbols by name. `-l, --limit <number>`, `-k, --kind <kind>` |
| `ccting node [name]` | One symbol's source with its callers and callees; with `-f, --file <file>`, a file with line numbers and what depends on it (`--offset`, `--limit`, `--symbols-only`) |
| `ccting callers <symbol>` | What calls it. `-f, --file <path>` narrows to one definition; `-l, --limit <number>` |
| `ccting callees <symbol>` | What it calls. Same options as `callers` |
| `ccting impact <symbol>` | What is affected by changing it. `-d, --depth <number>` |
| `ccting implementations <symbol>` | The types that implement or extend a trait, interface or class. `-d, --depth <number>` (1 to 6) |
| `ccting affected [files...]` | The test files that changed files reach. `--stdin` reads the file list from stdin; `-f, --filter <glob>` says which files count as tests; `-d, --depth <number>`; `-q, --quiet` prints paths only |
| `ccting files` | The project's files, from the index. `--filter <dir>`, `--pattern <glob>`, `--format tree\|flat\|grouped`, `--max-depth <number>`, `--no-metadata` |
| `ccting cycles [path]` | Circular imports between files. Exits 1 when there are any |

### Ask about a change

| Command | What it answers |
|---|---|
| `ccting grep <pattern>` | Text matches in every indexed file, grouped under the symbol that encloses each and ranked by incoming edges. `--in <path>`, `--fixed`, `-i, --ignore-case`, `--strict`, `--json` |
| `ccting blast` | The symbols and files that depend on the lines changed since a base ref, grouped by directory. `-b, --base <ref>`, `-d, --depth <number>`, `-f, --format <format>`, `--strict` |
| `ccting orphans` | The symbols added since the merge base of a base ref and HEAD with no callers found. `-b, --base <ref>` (required), `--json` |
| `ccting suspects` | List call edges the resolver bound by name only (std-collision (Rust and Swift), missing-import, several-definitions, low-confidence). Edge confidence is a ranking of how the edge was bound, not a probability. `-l, --limit <n\|all>`, `-e, --edges <n>`, `--json` |

### Answers for editing tools

These answer what Code Chi Xiu, the editing tool, needs before it changes code; an agent can use them directly too.
Each takes `-p, --path <path>` and `--json`; the JSON is the contract (`docs/SPEC-codegraph-server-2026-10-30.md`,
"Answers for Xiu"), and the text form prints the same facts as lines. A symbol is an id,
`<path>::<qualified name>` as answers give it (`src/app.rs::Server::start`), or a name; a name that matches several
symbols answers with the candidates. Every file an answer names carries the SHA-256 of its bytes on disk, and
`stale: true` when the index is behind the disk. Each is also an MCP tool, `codegraph_` and the command with `_` for
`-` (`codegraph_symbols_in`).

| Command | What it answers |
|---|---|
| `ccting symbol <symbol>` | One symbol's source, with its lines, byte range and kind |
| `ccting symbols-in <file>` | Every symbol in a file, with its lines |
| `ccting parse-check <file>` | Whether the content on stdin parses as that file's language, with each error's line and column. Writes nothing |
| `ccting changed <paths...>` | Tells Ting these files changed on disk; it re-reads them before its next answer about them |
| `ccting references <symbol>` | Every place the symbol is named (definition, use, import or test name), each marked verified or matched by name only |
| `ccting reachable <symbol>` | What reaches the symbol (calls, references, tests), and whether a caller is outside the repository |
| `ccting orphaned-by <symbols...>` | Which further symbols nothing would reach once these are deleted |
| `ccting module-path <file> <language>` | How other files name that file's items (`crate::a::b` in Rust, `pkg.mod` in Python) |
| `ccting imports <file>` | Each import in the file: its line, text, the names it brings in and where from |
| `ccting inline-check <symbol>` | Whether a function can be inlined: its one-statement body and parameters, or the reason not, with its call sites |

`module-path`, `imports` and `inline-check` answer for Rust and Python; for any other language they say it is not
supported yet.

### The server and the rest

| Command | What it does |
|---|---|
| `ccting daemon` | Show the running server: pid, version, uptime, socket and state folder. `--stop` stops it. Also `ccting daemons` |
| `ccting project list\|seed\|register\|pin\|unpin\|remove` | The projects the server knows. `seed <path>` gives a worktree an index now, copied from a sibling; `register <folder>` registers a folder over a base; a pinned project stays open instead of closing when idle; `remove` unregisters one and deletes nothing |
| `ccting version` | Print the version. Also `-V`, `--version` |
| `ccting help [command]` | Help |

The global options `--color` and `--no-color` force or disable ANSI colours; `NO_COLOR` is honoured.

## For agents

### MCP

Ting's MCP server speaks JSON-RPC on stdio. Register it in your client under the name `codegraph`:

```json
{
  "mcpServers": {
    "codegraph": {
      "command": "ccting",
      "args": ["serve", "--mcp"]
    }
  }
}
```

The tool names stay CodeGraph's: `codegraph_explore`, `codegraph_search`, `codegraph_callers`, `codegraph_callees`, `codegraph_impact`, `codegraph_node`,
`codegraph_status`, `codegraph_files`, `codegraph_grep`, `codegraph_blast`, `codegraph_orphans` and
`codegraph_suspects`.

- **One tool is listed by default.** `tools/list` shows `codegraph_explore` alone; the others can be called but
  are not listed. Set `CODEGRAPH_MCP_TOOLS` to a comma list (`explore,callers,impact`) to list and allow exactly
  those.
- **Every call needs `projectPath`,** the root of the code to query. A call without it is answered
  `missing argument: root path to the code you wish to query`.
- **A session answers for one repository:** the one it was launched in, and that repository's git worktrees. A
  path outside them gets guidance, not results. `-p, --path <path>` sets the launch directory.
- **`--focus <dir>`** (repeatable) narrows `codegraph_search` and `codegraph_explore` to those directories; pass
  `scope: "repo"` on a call to search the whole repository. `codegraph_callers` and `codegraph_impact` always
  cover the whole repository and list results outside the focus separately.
- **`fresh: true`** on any tool waits, within a bound, until the index matches the working tree before answering.
- **One server per machine.** Each `serve --mcp` process is a proxy to a single background server, which it starts
  when none is running. `CODEGRAPH_NO_DAEMON` changes nothing: a session or command that finds it set writes one
  line on stderr saying it is ignored (the prompt hook and botlink write none), and still goes through the server.

### botLink

For an agent that cannot hold an MCP connection, `ccting botlink` runs one MCP operation per process against the
server on this machine and prints exactly one JSON value:

```bash
ccting botlink ping
ccting botlink list
ccting botlink call codegraph_explore --projectPath "$PWD" --query "greet"
ccting botlink rpc '<json-rpc frame>'
```

`call` takes its arguments as `--<key> <value>` pairs, as one JSON object, or with `--args '<json object>'`. `rpc`
reads its frame from stdin when none is given. `--socket <path>` names the server's Unix socket; only a local
socket is accepted. Exit codes: 0 for a result, 2 when the tool answered with an error, 1 for a transport or
server failure, 64 for bad arguments. A link named `ccting-botLink` to the binary runs `botlink` directly.

### Hooks for Claude Code

Two commands are meant to be run by a harness, not typed: `ccting worktree-hook`, a `PreToolUse` hook for the
`codegraph` tools, and `ccting prompt-hook`, a `UserPromptSubmit` hook that adds code context to prompts about
code structure. Nothing installs them for you today.

## The index

- **Where.** `<project>/.codegraph/`. The main file is `tessera.db`, with its search files beside it. The folder
  carries its own `.gitignore`, so git leaves it out. Storage is built on Moot's PersistenceKit, over SQLite.
- **Beside CodeGraph.** Ting's index format is its own, and it neither reads nor writes CodeGraph's index.
  Both tools can index the same project; each keeps its own file in `.codegraph/`.
- **Staying current.** While the server has a project open, a background builder watches its files and syncs
  the index as they change. From the command line, `ccting sync` brings it up to date, and
  `ccting checkpoint --fresh` syncs and then reports.
- **Git hooks.** Where live watching is not available, `ccting init` offers to add a sync block to the
  repository's `post-commit`, `post-merge` and `post-checkout` hooks, so the index refreshes after a commit, pull
  or checkout. It installs them only when you agree, or when you pass `--yes`. Existing hook content is kept.
- **Worktrees.** A git worktree with no index gets one on its first call: copied from an indexed worktree of the
  same repository, or built in the background when there is none.
- **Server state.** The server keeps its lock, socket, logs and build queue in `~/.local/state/tessera`
  (`$XDG_STATE_HOME/tessera` when that is set to an absolute path), or in the absolute path `CODEGRAPH_STATE_DIR`
  names. CodeGraph's default is `~/.codegraph`, so the two stay apart unless `CODEGRAPH_STATE_DIR` points both at
  one folder.

## Ting and CodeGraph

Ting is built to serve the same MCP tools and CLI commands as CodeGraph, with the same output text. It adds:

| Addition | What it is |
|---|---|
| `grep` | Text search grouped by enclosing symbol |
| `blast` | What depends on the lines changed since a base ref |
| `orphans` | Symbols added since a base ref with no callers found |
| `suspects` | Call edges bound by name only |
| `--fresh` | `checkpoint --fresh` on the command line and `fresh: true` on the tools: sync first, then answer |
| Worktree indexes | An index for each git worktree, copied from a sibling on first use |
| botLink | One MCP operation per process, for agents that cannot hold a connection |

It leaves out CodeGraph's UI, installer, upgrade and telemetry.

The parsing kernel under `kernel/` is CodeGraph's `codegraph-kernel/`, under its MIT license, taken unchanged from
Codedaptive's fork of CodeGraph ([codedaptive/codegraph](https://github.com/codedaptive/codegraph)) at the commit
[`docs/KERNEL.md`](docs/KERNEL.md) records. A parser fix goes to that fork, and Ting moves its pin.

### Scorecards

Two scorecards, kept apart and never added together:

- **Parity with CodeGraph.** On the core answers (where a name is defined, what calls it, what it calls, what a
  change reaches), 68 answers compared: 0 different, 3 known differences.
- **Correct answers,** against 12 labelled example repos of hard cases. Ting finds 76 of 78 definitions, 88 of
  110 callers, 60 of 77 callees and 161 of 225 reach entries; CodeGraph finds 75, 81, 54 and 144. Ting names the
  reason an answer may be incomplete in 56 of 56 cases, CodeGraph in 0. Ting is right where CodeGraph is wrong in
  88 cases, and wrong where CodeGraph is right in 3.

[`docs/SCORECARD.md`](docs/SCORECARD.md) has both in full, the commit they were measured at, and where each wrong
answer went.

## How it fits Code Chi

Code Chi is a family of small tools for people and coding agents, each with one job. Each one works alone, and
they are built to be used together.

| Tool | Program | Its job |
|---|---|---|
| Code Chi Dan | `ccdan` | Turns a repository into a working team of coding agents, and connects the other tools |
| **Code Chi Ting** | `ccting` | Reads the code into an index and answers questions about it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks code against the rules a repository has chosen |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Runs a repository's tests and builds and keeps a receipt of each run |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Writes the version-control history: folders, saves, joins, landings, the guard |
| Code Chi Xiu | `ccxiu` | Changes source code by name |
| [`ccvcslib`](https://github.com/codedaptive/ccvcslib) | a library | The one Rust library through which Code Chi tools read and write version control |

The `ccting` program calls none of the other tools. It reads version control only through `ccvcslib`.

## Where to go next

- **An AI reading this repository:** [`AI_START_HERE.md`](AI_START_HERE.md), then [`llms.txt`](llms.txt).
- **The documents:** [`docs/README.md`](docs/README.md).
- **Changes:** [`CHANGELOG.md`](CHANGELOG.md).

## Security

Ting runs locally and reads the code you point it at. What it reads, writes and runs, and how to report a
problem, are in [`SECURITY.md`](SECURITY.md).

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

Ting is licensed under the MIT License, the same license as upstream CodeGraph. The third-party code in this
repository keeps its own licenses: the parsing kernel is MIT, Copyright (c) 2026 Colby Mchenry, and the vendored
grammars under `kernel/grammars/` and `kernel-grammars/grammars/` carry their own `LICENSE` files.
[`LICENSE`](LICENSE) lists each one.
