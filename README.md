<img src="docs/assets/ting-hero.png" alt="Code Chi Ting: ask your codebase anything, get the answer in one call. Callers, impact and symbols, instantly." width="100%">

<div align="center">

# Code Chi Ting

### Ask your codebase anything. Get the answer in one call.

</div>

Coding agents waste most of their effort finding their way around code: searching text, opening file after file,
and guessing at what calls what. Code Chi Ting has already read the code. Ask it where a symbol is defined, what
calls it, what a change would reach or which tests cover a file, and it answers in one call, with the source and
the call paths, from an index it keeps current as the code changes.

**One server per machine, not one per agent.** Run 80 agents and you run one Ting server: every agent, every project
and every git worktree talks to it over MCP on HTTP. Other code-graph tools run one server per agent: 80 agents means
80 servers, one Node process each, every one holding its own copy of the index. Ting's single, optimized server
gives that memory and CPU back to your machine, so everything else runs cleaner and builds faster. <!-- measured figure from the 80-session run goes here -->

- **Fast.** A cold index of a 2,852-file repository in 32-35 s, against 57-70 s for CodeGraph on the same machine
  ([scorecard](docs/SCORECARD.md#speed)). A new worktree copies its index from a sibling instead of rebuilding.
- **For agents:** MCP tools (`mcp__ccting__*`) over HTTP. The stdio relay is there only for clients that cannot speak
  HTTP, such as Claude Desktop. (Windows: the stdio relay in 0.2.0)
- **For people and scripts:** the same answers as commands (`ccting callers`, `ccting impact`, `ccting affected`),
  in a terminal or as JSON.
- **One native program.** No Node, no runtime to install. macOS, Linux and Windows.
- **Honest answers.** When an answer may be incomplete, Ting says so and says why.

Ting is one of the six [Code Chi](https://code-chi.ai) tools for teams of coding agents. Its index is built on
[MOOT](https://mootx01.ai)'s PersistenceKit; a MOOT-aware mode is planned.

## Why try it

Ting's own results, each with its record:

- **One call answers.** `explore` returns the line-numbered source of the symbols a question names and the call
  paths between them, in one call; `callers`, `impact` and `affected` answer the narrower questions.
  [First success](#first-success-in-five-minutes) shows a real answer on sharkdp/fd.
- **A first index in seconds.** On [sharkdp/fd](https://github.com/sharkdp/fd) at `5c8c805` (30 files) on a Mac,
  `ccting init` indexed 732 nodes and 2,478 edges in 1.6 s ([First success](#first-success-in-five-minutes)).
- **Fresh answers.** While the server has a project open, a background builder syncs the index as files change.
  `fresh: true` on a tool call, or `ccting checkpoint --fresh`, waits until the index matches the working tree, and
  every answer ends with an `Index:` line naming the commit and write it was read from ([The index](#the-index),
  [First success](#first-success-in-five-minutes)).
- **A new worktree copies its index.** A git worktree with no index gets one copied from an indexed worktree of the
  same repository on its first question, instead of a rebuild; `ccting project seed <path>` does it ahead of time
  ([The index](#the-index)).
- **Honest about completeness.** Every answer ends `Complete.` or `May be missing edges:` with the reason. On 12
  hand-labelled repos of hard cases, Ting names the expected reason in 56 of 56 cases
  ([`docs/SCORECARD.md`](docs/SCORECARD.md#correct-answers)).
- **Cold index.** mootx01-ce (2,852 files) in 35.1 s and 32.5 s, at a peak of 1.89 GB and 1.75 GB of memory
  ([`docs/SCORECARD.md`](docs/SCORECARD.md#speed)).
- **Right answers on hard code.** On those 12 repos (ambiguous names, dynamic dispatch, generated code, incomplete
  checkouts, labelled by hand before either tool ran), Ting finds 76 of 78 definitions, 88 of 110 callers, 60 of 77
  callees and 161 of 225 reach entries ([`docs/SCORECARD.md`](docs/SCORECARD.md#correct-answers)).

## How it compares

CodeGraph here is Codedaptive's fork, CodeGraph 1.6.2-sm.12 at commit `4fdda779`, run on the same machine
([`docs/SCORECARD.md`](docs/SCORECARD.md#the-commit)).

| | Ting | CodeGraph | Record |
|---|---|---|---|
| Cold index, mootx01-ce (2,852 files), two runs | 35.1 s, 32.5 s | 57.2 s, 70.3 s | [Speed](docs/SCORECARD.md#speed) |
| Peak memory, the same runs | 1.89 GB, 1.75 GB | 2.49 GB, 2.28 GB | [Speed](docs/SCORECARD.md#speed) |
| Processes at scale | One server per machine, for every agent, project and worktree | measuring: see the 80-session run <!-- 80-session figures --> | [Processes at scale](docs/SCORECARD.md#processes-at-scale) |
| Core answers (where defined, what calls, what it calls, what a change reaches) | 68 compared: 0 different, 3 known differences | the reference | [Parity](docs/SCORECARD.md#parity) |
| Correct answers on 12 labelled repos: definitions, callers, callees, reach | 76 of 78, 88 of 110, 60 of 77, 161 of 225 | 75, 81, 54, 144 | [Correct answers](docs/SCORECARD.md#correct-answers) |
| Names why an answer may be incomplete | 56 of 56 | 0 | [Correct answers](docs/SCORECARD.md#correct-answers) |
| Right where the other is wrong | 88 | 3 | [Correct answers](docs/SCORECARD.md#correct-answers) |

The two scorecards, parity and correct answers, are kept apart and never added together.
[`docs/SCORECARD.md`](docs/SCORECARD.md) has both in full and where each wrong answer went.

Ting answers the questions CodeGraph answers, with the same CLI commands; its MCP tools drop CodeGraph's
`codegraph_` prefix and its output names Ting. It adds:

| Addition | What it is |
|---|---|
| `grep` | Text search grouped by enclosing symbol |
| `blast` | What depends on the lines changed since a base ref |
| `orphans` | Symbols added since a base ref with no callers found |
| `suspects` | Call edges bound by name only |
| `--fresh` | `checkpoint --fresh` on the command line and `fresh: true` on the tools: sync first, then answer |
| Worktree indexes | An index for each git worktree, copied from a sibling on first use |
| botLink | One MCP operation per process, for agents that cannot hold a connection |
| One server per machine | Every session reaches one server over MCP on HTTP |

It leaves out CodeGraph's UI, installer, upgrade and telemetry.

## Get it

### Homebrew (macOS and Linux)

```bash
brew install codedaptive/codechi/ccting
```

Homebrew checks the download against the SHA-256 the formula pins.

### curl (macOS and Linux)

```bash
curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh
```

The script picks the build for your OS and architecture, checks its SHA-256 sum and the minisign signature on
`checksums.txt` (it needs `minisign` on your `PATH`), and on macOS checks the Developer ID signature. It installs to
`~/.ccting/bin` and links `ccting` into `~/.local/bin`, prints the installed version, and tells you how to put
`~/.local/bin` on your `PATH` if it is not there.

| Variable | Effect |
|---|---|
| `CCTING_VERSION` | Release tag to install, for example `v0.2.0` (default: the latest release) |
| `CCTING_INSTALL_DIR` | Where the binary goes (default `~/.ccting/bin`) |
| `CCTING_BIN_DIR` | Where the link goes (default `~/.local/bin`) |

Run the same command again to upgrade; [The index](#the-index) says what happens to a 0.1 index.

### Windows

Download the script, read it, then run it; do not pipe it into the shell. `-ExecutionPolicy Bypass` applies to this
one run only.

```powershell
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/ting/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

It verifies `checksums.txt` and its signature, installs into `%LOCALAPPDATA%\ccting\bin` and adds that folder to your
user `PATH`. Or take the zip by hand: `ccting-v0.2.0-windows-x64.zip` (or `-arm64`) from the
[releases page](https://github.com/codedaptive/ting/releases) holds `ccting.exe`; check it as below and put it on
your `PATH`.

### Check a download by hand

Every release on the [releases page](https://github.com/codedaptive/ting/releases) has builds for macOS and Linux
(arm64 and x86_64, `.tar.gz`) and Windows (arm64 and x64, `.zip`), with `checksums.txt` and its minisign signature
`checksums.txt.minisig`. In the folder you downloaded them to:

```bash
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 -c checksums.txt --ignore-missing   # Linux: sha256sum -c checksums.txt --ignore-missing
```

The key is also in [`distribution/minisign.pub`](distribution/minisign.pub).

### Remove it

First `ccting uninstall`, which removes exactly what `ccting install` placed, if you ran it. Then:

| Installed with | Remove with |
|---|---|
| Homebrew | `brew uninstall ccting` |
| curl | `curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh \| sh -s -- --uninstall` |
| Windows script | `powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall` |

`ccting uninit` in a project deletes that project's `.ccting/` folder.

## Wire it into your agents

`ccting install` sets Ting up for your user, without root. For each agent harness it finds (Claude, Codex, Cursor)
it writes a skill file, an MCP entry or both. The MCP entry connects over HTTP to the one Ting server on the
machine, and install registers a login service that starts that server and keeps it running: on macOS a launchd
LaunchAgent, `com.codedaptive.ccting`, at `~/Library/LaunchAgents/com.codedaptive.ccting.plist`; on Linux a
systemd user unit, `ccting.service`. `ccting daemon` shows the running server and its HTTP port.

A binary under `/opt/homebrew` or `/usr/local` (Homebrew on macOS) stays where it is. One anywhere else is copied to `~/.local/bin/ccting`, unless a file install did not place is
already there, such as the curl installer's link; then install uses the binary where it is and says so.
`--no-place` always leaves it. The full contract is
[`docs/SPEC-install-2026-11-18.md`](docs/SPEC-install-2026-11-18.md).

```bash
ccting install -y   # -y takes every default; from a build: target/release/ccting install -y
```

The MCP entry install writes:

```json
{
  "mcpServers": {
    "ccting": {
      "type": "http",
      "url": "http://127.0.0.1:<port>/mcp",
      "headers": {
        "Ccting-Launch-Dir": "${PWD}",
        "Ccting-Tools": "${CCTING_MCP_TOOLS:-}"
      }
    }
  }
}
```

`<port>` is the number in `~/.local/state/tessera/http-port`, in the state folder. `Ccting-Launch-Dir` is the folder
the session runs in: the session answers for that repository and its worktrees. `Ccting-Tools` carries
`CCTING_MCP_TOOLS`, the tools to list (`explore` alone when it is unset); the `:-` default keeps Claude Code from refusing an unset variable. An
optional `"Ccting-Focus": "<dir>,<dir>"` header narrows `search` and `explore` to those folders.

| Command or option | What it does |
|---|---|
| `ccting install` | Copies the binary to `~/.local/bin/ccting`, offers to wire the agent harnesses it finds with MCP over HTTP, and registers the login service |
| `--target <list>` | The harnesses to wire (`claude`, `codex`, `cursor`) instead of the interactive picker |
| `--mode skill\|mcp\|both` | Write Ting's skill file, wire its MCP server, or both. `mcp` writes the HTTP entry and the login service (`serve --mcp` where the client takes no URL, and on Windows) |
| `--location local` | Write the skill file into this project instead of the home folder (Claude) |
| `-y` | No prompts: every detected harness, mode both. A run with no terminal does the same |
| `--no-place` | Use the binary where it is instead of copying it; implied when it runs from `/opt/homebrew` or `/usr/local` |
| `ccting uninstall` | Remove exactly what install placed, the login service included, and nothing else; it asks nothing |

Install never overwrites what it did not write. Where a harness already has an MCP entry named `ccting` that
install did not write, install leaves it, skips the MCP step for that harness and says so. A `codegraph` entry
(CodeGraph's own) is a different name, and install leaves it alone. It records each thing it placed
in its state folder, `~/.local/state/tessera` (`$XDG_STATE_HOME` is followed when set), and `uninstall` removes what that record names. It never touches a
project's index or the server's state.

The program is `ccting`, its one name, and Ting writes `ccting` in every command line it prints or installs.

### Without HTTP

The stdio relay, `ccting serve --mcp`, is only for clients that cannot take a URL, such as Claude Desktop, and for
Windows in 0.2.0, where install writes this entry and registers no service:

```json
{
  "mcpServers": {
    "ccting": {
      "command": "ccting",
      "args": ["serve", "--mcp"]
    }
  }
}
```

The relay finds the machine's server or starts it. `-p, --path <path>` and `--focus <dir>` on its command line do
what the `Ccting-Launch-Dir` and `Ccting-Focus` headers do.

## First success in five minutes

In any git repository you have checked out:

```bash
ccting init -y .              # build the index into .ccting/
ccting status                 # what it holds; ends with "Index is up to date"
ccting query <word>           # symbols whose names match
ccting node <function>        # one symbol's source, with what calls it
ccting callers <function>     # every caller, with file and line
ccting impact <function>      # what changing it would reach
ccting affected <file>        # the test files that reach a changed file
```

This is what it looks like on [sharkdp/fd](https://github.com/sharkdp/fd) at `5c8c805`, 30 files, on a Mac:

```text
$ ccting init -y .
┌  Initializing Ting
│
◆  Initialized in /home/you/fd
│
Scanning files...
Parsing code...
Resolving refs...
Linking dynamic dispatch...
│
◆  Indexed 30 files
│
●  732 nodes, 2,478 edges in 1.6s
│
└  Done

$ ccting callers build_regex_matcher
Callers of "build_regex_matcher" (1):

function build_regex_matcher (rust) — src/patterns.rs:145
function    build_patterns
  src/patterns.rs:99

May be missing edges: 24 files not in the index
Index: 5c8c8050820e7d52294023dacbf1b93b8be119ca write 1
```

Every answer ends with two lines. `Complete.` or `May be missing edges:` says whether anything could be missing
from this answer, and why; here the 24 files are the repository's files that are not source code Ting parses
(documents, licences, configuration). `Index:` names the commit and write the answer was read from.

To give the same answers to an AI agent, see [Wire it into your agents](#wire-it-into-your-agents).

## When it fails

| What you see | Exit | Do this |
|---|---|---|
| `ccting: command not found` | 127, from your shell | Put `~/.local/bin` (curl), `%LOCALAPPDATA%\ccting\bin` (Windows) or your build's `target/release/` on your `PATH`, and open a new terminal |
| `✗ Ting not initialized in <folder>` | 1 | `ccting init -y .` in the project, or pass `-p <project>` |
| `Refusing to initialize in / — it looks like the filesystem root.` (or your home folder) | 1 | Run `init` inside one project; `--force` if you mean it |
| `error: unknown command '<word>'` or `error: missing required argument '<name>'` | 1 | `ccting --help`, or `ccting help <command>` |
| `ccting checkpoint` prints `fresh=no` | 3 | The index is behind your files: `ccting sync`, or `ccting checkpoint --fresh` |
| `ccting cycles` lists groups of files | 1 | That is its answer: those files import each other in a circle |

`ccting status` in a folder with no index says `Not initialized` and `Run "ccting init" to initialize`, and exits 0.
If indexing reports a lock left by a process that died, `ccting unlock` removes it.

## Contribute

A fresh clone builds with plain cargo. You need a stable Rust toolchain, a C compiler (the vendored grammars are
C), `git` and network access: cargo fetches Moot's PersistenceKit, QueueKit and CorpusKit and `ccvcslib` from their
public GitHub repositories by tag.

```bash
git clone https://github.com/codedaptive/ting
cd ting
cargo build --release --locked -p tessera --bin ccting   # the binary is target/release/ccting
cargo test --locked -p name-segments                     # one crate's tests
```

A fresh clone of `main` at `8527ec1b` built this way in 6 min 53 s on a Mac, and `name-segments` passed its
7 tests. Every crate is a folder under `crates/` with its own tests; `cargo test -p <crate>` runs them.

To send a change: open an issue saying what you saw, then a pull request with the tests that prove the fix.
[`CONTRIBUTING.md`](CONTRIBUTING.md) says where a fix belongs, how the code is written and the `make` targets the
maintainers use. Wrong answers are the most useful report: the command, what Ting said, what you expected, and the
smallest code that shows it.

## Who it is for

- **Coding agents.** An agent that speaks MCP connects to the machine's Ting server over MCP on HTTP and asks
  `explore` for the source of the symbols a task touches, with the call paths between them. An agent that cannot
  hold an MCP connection runs `ccting botlink`, one process per question.
- **People working beside agents.** Every answer is also a command: `ccting callers`, `ccting impact`,
  `ccting affected` and the rest print the same facts in a terminal or as JSON for a script.
- **Teams that run many working copies of one repository.** A git worktree with no index gets one copied from an
  indexed worktree of the same repository on its first call, so each agent's checkout answers for its own files.

## What it is not

- **Not a writer.** Ting reads and reports. It never changes your code and never commits, stages, checks out or
  moves a ref. Inside a project it writes only its own `.ccting/` folder, with one exception you choose:
  `ccting init` can add a sync block to the repository's git hooks (see [The index](#the-index)).
- **Not a compiler, linter or test runner.** It reports structure. Whether the code is correct is still the job
  of your compiler, tests and linter.
- **Not semantic search.** `explore` and `query` match names and indexed code words, not meaning.
- **Not a hosted service.** Everything runs on your machine. The server listens on a local Unix socket and, for MCP over HTTP, on
  `127.0.0.1` only, never on another interface. Neither has access control beyond the repository a session was
  launched in ([`SECURITY.md`](SECURITY.md)).
- **Not all of CodeGraph.** Ting has no web UI, and no `telemetry` or `upgrade` command.

Calls across files are resolved by name where nothing better is known, so an ambiguous call can be bound to the
wrong definition. `ccting suspects` lists the edges bound that way.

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
| `ccting init [path]` | Create `.ccting/` and build the first index. `-y, --yes` no prompts; `-f, --force` allow a home folder or root; `-v, --verbose` |
| `ccting index [path]` | Rebuild the whole index from scratch. `-q, --quiet`, `-v, --verbose`, `-f, --force` |
| `ccting sync [path]` | Bring the index up to date with the files changed since the last index. `-q, --quiet` |
| `ccting status [path]` | Files, symbols and edges in the index, and whether it is up to date |
| `ccting checkpoint [path]` | The git state the index reflects (HEAD, a hash of uncommitted changes, files pending). Exit 0 when fresh, 3 when not. `--fresh` syncs first, then reports |
| `ccting unlock [path]` | Remove a stale lock file that is blocking indexing |
| `ccting uninit [path]` | Delete the project's `.ccting/` folder. `-f, --force` skips the confirmation |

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
`stale: true` when the index is behind the disk. Each is also an MCP tool, named as the command with `_` for
`-` (`symbols_in`).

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
| `ccting daemon` | Show the running server: pid, version, uptime, socket, HTTP port and state folder. `--stop` stops it. Also `ccting daemons` |
| `ccting project list\|seed\|register\|pin\|unpin\|remove` | The projects the server knows. `seed <path>` gives a worktree an index now, copied from a sibling; `register <folder>` registers a folder over a base; a pinned project stays open instead of closing when idle; `remove` unregisters one and deletes nothing |
| `ccting version` | Print the version. Also `-V`, `--version` |
| `ccting help [command]` | Help |

The global options `--color` and `--no-color` force or disable ANSI colours; `NO_COLOR` is honoured.

## For agents

### MCP

Ting's server speaks MCP streamable HTTP on `127.0.0.1`; the entry is in
[Wire it into your agents](#wire-it-into-your-agents). `ccting serve --mcp` is the stdio relay for clients without
HTTP ([Without HTTP](#without-http)).

The tools are `explore`, `search`, `callers`, `callees`, `impact`, `node`, `status`, `files`, `grep`, `blast`,
`orphans` and `suspects`, with the editing tools' answers above; a client shows them as `mcp__ccting__explore`
and so on.

- **One tool is listed by default.** `tools/list` shows `explore` alone; the others can be called but
  are not listed. Set `CCTING_MCP_TOOLS` to a comma list (`explore,callers,impact`) to list and allow exactly
  those; the `Ccting-Tools` header carries it to the server.
- **Every call needs `projectPath`,** the root of the code to query. A call without it is answered
  `missing argument: root path to the code you wish to query`.
- **A session answers for one repository:** the one it was launched in, and that repository's git worktrees. A
  path outside them gets guidance, not results. The `Ccting-Launch-Dir` header sets the launch directory, or
  `-p, --path <path>` on `serve --mcp`.
- **Focus.** The `Ccting-Focus` header (or `--focus <dir>`, repeatable, on `serve --mcp`) narrows `search` and
  `explore` to those directories; pass `scope: "repo"` on a call to search the whole repository. `callers` and
  `impact` always cover the whole repository and list results outside the focus separately.
- **`fresh: true`** on any tool waits, within a bound, until the index matches the working tree before answering.
- **One server per machine.** Every HTTP session reaches the one server the login service keeps running; a
  `serve --mcp` relay finds it or starts it. `CCTING_NO_DAEMON` changes nothing: a session or command that finds it
  set writes one line on stderr saying it is ignored (the prompt hook and botlink write none), and still goes
  through the server.

### botLink

For an agent that cannot hold an MCP connection, `ccting botlink` runs one MCP operation per process against the
server on this machine and prints exactly one JSON value:

```bash
ccting botlink ping
ccting botlink list
ccting botlink call explore --projectPath "$PWD" --query "greet"
ccting botlink rpc '<json-rpc frame>'
```

`call` takes its arguments as `--<key> <value>` pairs, as one JSON object, or with `--args '<json object>'`. `rpc`
reads its frame from stdin when none is given. `--socket <path>` names the server's Unix socket; only a local
socket is accepted. Exit codes: 0 for a result, 2 when the tool answered with an error, 1 for a transport or
server failure, 64 for bad arguments. A link named `ccting-botLink` to the binary runs `botlink` directly.

### Hooks for Claude Code

Two commands are meant to be run by a harness, not typed: `ccting worktree-hook`, a `PreToolUse` hook for the
`mcp__ccting__*` tools, and `ccting prompt-hook`, a `UserPromptSubmit` hook that adds code context to prompts about
code structure. Nothing installs them for you today.

## The index

- **Where.** `<project>/.ccting/`. The main file is `tessera.db`, with its search files beside it. The folder
  carries its own `.gitignore`, so git leaves it out. Storage is built on Moot's PersistenceKit, over SQLite.
- **Beside CodeGraph.** Ting's index format and folder are its own: it never reads, writes or removes
  `.codegraph/`, so both tools can index the same project. A `.codegraph/` index from 0.1 is not read; 0.2 builds
  `.ccting/` fresh, and the old folder can be removed by hand if CodeGraph is no longer used.
- **Staying current.** While the server has a project open, a background builder watches its files and syncs
  the index as they change. From the command line, `ccting sync` brings it up to date, and
  `ccting checkpoint --fresh` syncs and then reports.
- **Git hooks.** Where live watching is not available, `ccting init` offers to add a sync block to the
  repository's `post-commit`, `post-merge` and `post-checkout` hooks, so the index refreshes after a commit, pull
  or checkout. It installs them only when you agree, or when you pass `--yes`. Existing hook content is kept.
- **Worktrees.** A git worktree with no index gets one on its first call: copied from an indexed worktree of the
  same repository, or built in the background when there is none.
- **Server state.** The server keeps its lock, socket, logs and build queue in `~/.local/state/tessera`
  (`$XDG_STATE_HOME/tessera` when that is set to an absolute path), or in the absolute path `CCTING_STATE_DIR`
  names. Ting reads no `CODEGRAPH_*` variable, so CodeGraph's state folder and settings stay its own.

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

Start at [Contribute](#contribute); the details are in [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Origin

Ting began as a Rust rewrite of [CodeGraph](https://github.com/colbymchenry/codegraph), checked against it answer for
answer, and credits it as its origin. It does not share CodeGraph's name, tool names or index folder, so both can be
installed side by side.

The parsing kernel under `kernel/` is CodeGraph's `codegraph-kernel/`, under its MIT license, taken unchanged from
Codedaptive's fork of CodeGraph ([codedaptive/codegraph](https://github.com/codedaptive/codegraph)) at the commit
[`docs/KERNEL.md`](docs/KERNEL.md) records. A parser fix goes to that fork, and Ting moves its pin.

## License

Ting is licensed under the MIT License, the same license as upstream CodeGraph. The third-party code in this
repository keeps its own licenses: the parsing kernel is MIT, Copyright (c) 2026 Colby Mchenry, and the vendored
grammars under `kernel/grammars/` and `kernel-grammars/grammars/` carry their own `LICENSE` files.
[`LICENSE`](LICENSE) lists each one.
