<div align="center">

# Ting

### Code intelligence for coding agents, in one binary.

</div>

Ting reads a codebase and answers questions about it: where a symbol is defined, what calls it, what a change
would reach, and which tests cover a file. It builds an index of the code once, keeps it in a `.codegraph/` folder
inside the project, and answers from that index on the command line (`ccting`) and as MCP tools.

Ting is a Rust rewrite of [CodeGraph](https://github.com/colbymchenry/codegraph), checked answer for answer against
it: [`docs/SCORECARD.md`](docs/SCORECARD.md) has the counts and names the CodeGraph build compared.

**Version 0.1.0 is released**, with packages for macOS, Linux and Windows; see [Install](#install). The license is
MIT.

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
- **Not a hosted service.** Everything runs on your machine. The server listens on a local socket and on the
  loopback address `127.0.0.1`, never on another interface. It has no accounts and no tokens: a session is limited
  to the repository it was launched in, and nothing else limits which local process may ask
  ([`SECURITY.md`](SECURITY.md)).
- **Not all of CodeGraph.** Ting has no web UI, and no `telemetry` or `upgrade` command.

## Install

The program is `ccting`, its one name. Each release publishes six archives on the repository's
[Releases](https://github.com/codedaptive/ting/releases) page: macOS and Linux for arm64 and x86_64
(`ccting-<version>-<os>-<arch>.tar.gz`) and Windows for x64 and arm64 (`ccting-<version>-windows-<arch>.zip`), with
`checksums.txt` and its minisign signature, `checksums.txt.minisig`. The macOS builds run on macOS 11.0 and later.

### Homebrew (macOS and Linux)

```bash
brew install codedaptive/codechi/ccting
```

The tap is [`codedaptive/homebrew-codechi`](https://github.com/codedaptive/homebrew-codechi). The release workflow
notifies it of each release that is not a pre-release.

### curl (macOS and Linux)

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh
```

The script picks the archive for your OS and architecture and checks it before it installs anything, stopping at
the first check that fails:

1. the minisign signature on `checksums.txt`, against the release key (it needs `minisign` on your `PATH`, and
   says how to install it when it is missing);
2. the archive's SHA-256 sum, against `checksums.txt`;
3. on macOS, the binary's Developer ID signature, which must be Codedaptive's, and Gatekeeper's verdict.

It installs to `~/.ccting/bin` and links `ccting` into `~/.local/bin`. It prints the installed version, tells you
how to put `~/.local/bin` on your `PATH` if it is not there, and warns when another `ccting` earlier on your
`PATH` would run instead.

| Variable | Effect |
|---|---|
| `CCTING_VERSION` | Release tag to install, for example `v0.1.0` (default: the latest release) |
| `CCTING_INSTALL_DIR` | Where the binary goes (default `~/.ccting/bin`) |
| `CCTING_BIN_DIR` | Where the link goes (default `~/.local/bin`) |

Upgrade by running the command again. To remove it, run `ccting uninstall` first (it removes what
`ccting install` wired), then:

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh -s -- --uninstall
```

### Windows

Download the script, read it, then run it; do not pipe it into the shell. `-ExecutionPolicy Bypass` applies to this
one run only and changes no system setting.

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/ting/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

It downloads the zip for your architecture, verifies the minisign signature on `checksums.txt` and then the zip's
SHA-256 sum, and refuses a `ccting.exe` whose Authenticode signature is present but invalid. When `minisign` is not
installed it tries `winget`, then a download pinned by SHA-256 that it uses for that run only. It installs into
`%LOCALAPPDATA%\ccting\bin` and adds that folder to your user `PATH`. `-Version v0.1.0` installs a named release; `-Uninstall` runs `ccting uninstall`,
then removes the binary and the `PATH` entry.

### Checking a download yourself

The release key is [`distribution/minisign.pub`](distribution/minisign.pub), key ID `BC4D1E6ABCB5B788`; both install
scripts carry the same key. With an archive, `checksums.txt` and `checksums.txt.minisig` from one release in a
folder:

```bash
minisign -V -p distribution/minisign.pub -m checksums.txt -x checksums.txt.minisig
shasum -a 256 ccting-v0.1.0-macos-arm64.tar.gz    # compare with that file's line in checksums.txt
```

[`SECURITY.md`](SECURITY.md#verifying-your-binary) says what each check proves.

### Build from source

The second way. You need a recent stable Rust toolchain, a C compiler (the vendored grammars are compiled as C),
`make` and `git`. From a clone of this repository:

```bash
make bin-release
```

This runs `cargo build --release -p tessera --bin ccting` and leaves `ccting` in cargo's release folder
(`target/release/` unless you have set another). Where `make` is not available, run that cargo command yourself.
Then put the binary in place with `ccting install`, below.

> **The build fetches git dependencies.** The workspace manifest (`Cargo.toml`) takes Moot's PersistenceKit and
> QueueKit from `https://github.com/codedaptive/moot-system` and CorpusKit from
> `https://github.com/codedaptive/moot-memory`, both at Moot's SDK tag `v1.1.8`, and `ccvcslib` from
> `https://github.com/codedaptive/ccvcslib` at the tag the manifest pins. Cargo needs network access. The grammar
> crate (`kernel-grammars/`) is in this repository.

At run time Ting calls `git` for projects that are git repositories.

### Wire it into your agent: `ccting install`

`ccting install` sets Ting up for your user, without root: it wires the agent harnesses it finds and, for a binary
you built yourself, copies it to `~/.local/bin/ccting`. The full contract is
[`docs/SPEC-install-2026-11-18.md`](docs/SPEC-install-2026-11-18.md).

```bash
ccting install                        # after Homebrew or the curl script: choose the harnesses to wire
target/release/ccting install -y      # after a source build: place the binary, wire everything found
```

| Command or option | What it does |
|---|---|
| `ccting install` | Copies the binary to `~/.local/bin/ccting` and offers to wire the agent harnesses it finds |
| `--target <list>` | The harnesses to wire, comma-separated (`claude`, `codex`, `cursor`), instead of the interactive picker |
| `--mode skill\|mcp\|both` | Write Ting's skill file, wire its MCP server, or both |
| `--location global\|local` | `local` writes Claude's skill file and MCP entry into this project instead of the home folder |
| `-y`, `--yes` | No prompts: every detected harness, mode both. A run with no terminal does the same |
| `--no-place` | Use the binary where it is instead of copying it; implied when it runs from `/opt/homebrew` or `/usr/local` |
| `ccting uninstall` | Remove exactly what install placed, and nothing else; it asks nothing |

Install never overwrites what it did not write. When `~/.local/bin/ccting` already exists and install did not put
it there (the curl script's link, for one), install leaves it and uses the running binary. Homebrew's Linux prefix
is not one install recognises, so pass `--no-place` there to keep Homebrew's binary as the only copy. Where a harness already
has an MCP entry named `codegraph` (from CodeGraph itself), install leaves it, skips the MCP step for that harness
and says so. It records each thing it placed in `install.json` in its state folder, `~/.local/state/tessera`
(`$XDG_STATE_HOME/tessera` when that is set to an absolute path), and `uninstall` removes what that record names. It
never touches a project's index or the server's state.

### Names you will see on disk

The product is Ting and the command is `ccting`. Three on-disk names keep the engine's internal name, `tessera`:
the index file (`.codegraph/tessera.db`), the state folder (`~/.local/state/tessera`) and the skill folder install
writes (`skills/tessera/`). The MCP server and its tools keep CodeGraph's names (`codegraph`, `codegraph_explore`),
because clients and hooks are configured with them.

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
of it, and the filesystem root unless you pass `--force`. It may ask one question, about git hooks; `--yes` skips
the question and takes the default (see [The index](#the-index)). `status` ends with `Index is up to date` when the
index matches the files.

Ting prints CodeGraph's messages as CodeGraph wrote them, so its output says "CodeGraph" in places
("Initializing CodeGraph", "CodeGraph Status"). That is Ting speaking.

## Languages

The index recognises TypeScript, JavaScript, TSX, JSX, ArkTS, Python, Go, Rust, Java, C, C++, C#, Razor, PHP,
Ruby, Swift, Kotlin, Dart, Svelte, Vue, Astro, Liquid, Pascal, Scala, Lua, Luau, Objective-C, R, Solidity, Nix,
YAML, Twig, XML, `.properties` files, CFML (with CFScript and CFQuery), COBOL, VB.NET, Erlang and Terraform. The
list is CodeGraph's (`crates/shared/src/language.rs`). Recognising a language is not a promise about every
construct in it: [`docs/SCORECARD.md`](docs/SCORECARD.md) shows where answers are wrong, and why.

## Commands

`ccting --help` lists them. `ccting help <command>` or `ccting <command> --help` prints a command's options,
except for `grep`, `blast`, `orphans`, `daemon`, `botlink` and the symbol-level commands, which do not answer
`--help`; their options are given below. Commands that take `-p, --path <path>` look for the index at that project
instead of the working directory. Most accept `-j, --json`.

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
| `ccting impact <symbol>` | What is affected by changing it. `-f, --file <path>`, `-d, --depth <number>` |
| `ccting implementations <symbol>` | The types that implement or extend a trait, interface or class. `-d, --depth <number>` (1 to 6) |
| `ccting affected [files...]` | The test files that changed files reach. `--stdin` reads the file list from stdin; `-f, --filter <glob>` says which files count as tests; `-d, --depth <number>`; `-q, --quiet` prints paths only |
| `ccting files` | The project's files, from the index. `--filter <dir>`, `--pattern <glob>`, `--format tree\|flat\|grouped`, `--max-depth <number>`, `--no-metadata` |
| `ccting cycles [path]` | Circular imports between files. Exits 1 when there are any |

### Ask about a change

| Command | What it answers |
|---|---|
| `ccting grep <pattern>` | Text matches in every indexed file, grouped under the symbol that encloses each and ranked by incoming edges. `--in <path>`, `--fixed`, `-i, --ignore-case`, `--strict`, `--json` |
| `ccting blast` | The symbols and files that depend on the lines changed since a base ref, grouped by directory. `-b, --base <ref>`, `-d, --depth <n\|all>`, `-f, --format text\|json\|markdown`, `--strict` |
| `ccting orphans` | The symbols added since the merge base of a base ref and HEAD with no callers found. `-b, --base <ref>` (required), `--json` |
| `ccting suspects` | The call edges the resolver bound by name only (std-collision (Rust and Swift), missing-import, several-definitions, low-confidence). Edge confidence is a ranking of how the edge was bound, not a probability. `-l, --limit <n\|all>`, `-e, --edges <n>`, `--json` |

### Symbol-level answers, for editing tools

Ten commands answer the questions a tool asks before it changes code by name. Each prints the same answer as the
MCP tool of the same name (`symbol` is `codegraph_symbol`, `symbols-in` is `codegraph_symbols_in`, and so on), and
each takes `-p, --path <path>` and `--json`.

| Command | What it answers |
|---|---|
| `ccting symbol <symbol>` | One symbol's place, byte span, file hash and source, by id or name |
| `ccting symbols-in <file>` | Every symbol of one file with its lines and byte spans, and the file's hash |
| `ccting references <symbol>` | Every place where the symbol's own name is written, so that replacing each span renames it |
| `ccting reachable <symbol>` | Who reaches the symbol: each use the index counts, and whether a caller may sit outside this folder |
| `ccting orphaned-by <symbols...>` | Which further symbols deleting these would leave unreached |
| `ccting inline-check <symbol>` | Whether one function or method can be inlined |
| `ccting module-path <file> <language>` | How other files name one file's items |
| `ccting imports <file>` | Each import statement in one file, at any depth, in order |
| `ccting changed <paths...>` | Re-reads changed files into the index now, and lists the paths accepted and refused |
| `ccting parse-check <path>` | Whether the text on stdin parses as that file would, and where each error is |

### The server and the rest

| Command | What it does |
|---|---|
| `ccting serve --mcp` | Run as the MCP server on stdio. `--focus <dir>` (repeatable), `-p, --path <path>`; see [For agents](#for-agents) |
| `ccting daemon` | Show the running server: pid, version, uptime, socket, HTTP address and state folder. `--stop` stops it. Also `ccting daemons` |
| `ccting project list\|seed\|register\|pin\|unpin\|remove` | The projects the server knows. `seed <path>` gives a worktree an index now, copied from a sibling worktree; `register <folder> --base <base>` registers a folder over a base; a pinned project stays open instead of closing when idle; `remove` unregisters one and deletes nothing |
| `ccting botlink ping\|list\|call\|rpc` | One MCP operation per process; see [botLink](#botlink) |
| `ccting install`, `ccting uninstall` | Set Ting up for your user, and remove what that placed; see [Install](#wire-it-into-your-agent-ccting-install) |
| `ccting version` | Print the version and the build's commit, `0.1.0 (<commit>)`. Also `-v`, `-V`, `--version` |
| `ccting help [command]` | Help |

The global options `--color` and `--no-color` force or disable ANSI colours; `NO_COLOR` is honoured.

## For agents

### MCP

Ting's MCP server speaks JSON-RPC on stdio. `ccting install --mode mcp` writes the entry for Claude Code, Codex or
Cursor. By hand, register it in your client under the name `codegraph`:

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

The tool names stay CodeGraph's: `codegraph_explore`, `codegraph_search`, `codegraph_callers`, `codegraph_callees`,
`codegraph_impact`, `codegraph_node`, `codegraph_status`, `codegraph_files`, `codegraph_grep`, `codegraph_blast`,
`codegraph_orphans` and `codegraph_suspects`. Ting adds the symbol-level tools: `codegraph_symbol`,
`codegraph_symbols_in`, `codegraph_changed`, `codegraph_parse_check`, `codegraph_references`, `codegraph_reachable`,
`codegraph_orphaned_by`, `codegraph_module_path`, `codegraph_imports` and `codegraph_inline_check`.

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
  when none is running. `CODEGRAPH_NO_DAEMON` changes nothing: a command that finds it set writes one line on
  stderr saying it is ignored, and still goes through the server.
- **MCP over HTTP, on this machine only.** The background server also answers MCP at
  `http://127.0.0.1:<port>/mcp`. `ccting daemon` prints the address; the port is recorded in the file `http-port`
  in the server's state folder. It refuses a request whose `Host` or `Origin` is not local.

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
reads its frame from stdin when none is given. `--socket <path>` names the server's local socket and
`--http [<url>]` its loopback HTTP address; anything that is not on this machine is refused. Exit codes: 0 for a
result, 2 when the tool answered with an error, 1 for a transport or server failure, 64 for bad arguments. A link
named `ccting-botLink` to the binary runs `botlink` directly.

### Hooks for Claude Code

Two commands are meant to be run by a harness, not typed: `ccting worktree-hook`, a `PreToolUse` hook for the
`codegraph` tools, and `ccting prompt-hook`, a `UserPromptSubmit` hook that adds code context to prompts about
code structure. `ccting install` does not wire them; add them to your harness settings yourself.

## The index

- **Where.** `<project>/.codegraph/`. The main file is `tessera.db`, with its search files beside it. The folder
  carries its own `.gitignore`, so git leaves it out. Storage is built on Moot's PersistenceKit, over SQLite.
  `CODEGRAPH_DIR` names another folder in place of `.codegraph`.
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
- **Server state.** The server keeps its lock, socket, log, HTTP port record and build queue in
  `~/.local/state/tessera` (`$XDG_STATE_HOME/tessera` when that is set to an absolute path), or in the absolute
  path `CODEGRAPH_STATE_DIR` names. CodeGraph's default is `~/.codegraph`, so the two stay apart unless
  `CODEGRAPH_STATE_DIR` points both at one folder.

## Ting and CodeGraph

Ting serves CodeGraph's MCP tools and CLI commands under the same names and with CodeGraph's output text; the
parity scorecard below counts how closely the answers match. It adds:

| Addition | What it is |
|---|---|
| `grep` | Text search grouped by enclosing symbol |
| `blast` | What depends on the lines changed since a base ref |
| `orphans` | Symbols added since a base ref with no callers found |
| `suspects` | Call edges bound by name only |
| Symbol-level commands and tools | `symbol`, `symbols-in`, `references`, `reachable`, `orphaned-by`, `inline-check`, `module-path`, `imports`, `changed` and `parse-check`, for tools that edit code by name |
| `--fresh` | `checkpoint --fresh` on the command line and `fresh: true` on the tools: sync first, then answer |
| Worktree indexes | An index for each git worktree, copied from a sibling on first use |
| botLink | One MCP operation per process, for agents that cannot hold a connection |
| `install`, `uninstall` | Its own setup: place the binary, wire the harnesses, remove exactly that |

It leaves out CodeGraph's web UI, `upgrade` and `telemetry`.

The parsing kernel under `kernel/` is CodeGraph's `codegraph-kernel/`, under its MIT license, copied unchanged from
the repository and commit [`docs/KERNEL.md`](docs/KERNEL.md) records. A parser fix goes to that repository, and
Ting moves its pin.

### Scorecards

Two scorecards, kept apart and never added together:

- **Parity with CodeGraph.** On the core answers (where a name is defined, what calls it, what it calls, what a
  change reaches), 68 answers compared: 0 different, 3 known differences.
- **Correct answers,** against 12 labelled example repos of hard cases. Ting finds 76 of 78 definitions, 88 of
  110 callers, 60 of 77 callees and 161 of 225 reach entries; CodeGraph finds 75, 81, 54 and 144. Ting names the
  reason an answer may be incomplete in 56 of 56 cases, CodeGraph in 0. Ting is right where CodeGraph is wrong in
  88 cases, and wrong where CodeGraph is right in 3.

These are the figures for the current source. [`docs/SCORECARD.md`](docs/SCORECARD.md) has both in full, the
commit they were measured at, the CodeGraph build compared, where each wrong answer went, and what has changed
since the scorecard published with v0.1.0.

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

The `ccting` program calls none of the other tools. It reads version control only through `ccvcslib`. Its
symbol-level commands and tools are the questions an editing tool such as Xiu asks before it changes code.

## Status

- **Released:** version 0.1.0, tag `v0.1.0`, the first release. Packages for macOS, Linux and Windows.
- **Measured:** the two scorecards above. [`docs/SCORECARD.md`](docs/SCORECARD.md) is measured on the current
  source and says what changed since the one published with v0.1.0.
- **Known limits:** `--help` is not answered by `grep`, `blast`, `orphans`, `daemon`, `botlink` or the symbol-level
  commands. Cross-file calls can be bound by name; `ccting suspects` lists them.
- **Changes:** [`CHANGELOG.md`](CHANGELOG.md).

## Where to go next

- **An AI reading this repository:** [`AI_START_HERE.md`](AI_START_HERE.md), then [`llms.txt`](llms.txt).
- **The documents:** [`docs/README.md`](docs/README.md).
- **Security:** Ting runs locally and reads the code you point it at. What it reads, writes and runs, how to check
  a download, and how to report a problem are in [`SECURITY.md`](SECURITY.md).
- **Contributing:** [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

Ting is licensed under the MIT License, the same license as upstream CodeGraph. The third-party code in this
repository keeps its own licenses: the parsing kernel is MIT, Copyright (c) 2026 Colby Mchenry, and the vendored
grammars under `kernel/grammars/` and `kernel-grammars/grammars/` carry their own `LICENSE` files.
[`LICENSE`](LICENSE) lists each one.
