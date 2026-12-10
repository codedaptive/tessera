# Security Policy

Ting runs on your machine, as you, and reads the code you point it at. This document says what it touches, what
it does not defend against, how to check that a download is ours, and how to report a problem.

## What Ting does on your machine

### Reads

- **The files of a project you index,** under the project root, leaving out what the project's ignore rules leave
  out.
- **Git, read-only.** For a project in a git repository it asks git where the working copy is, which files are
  tracked or ignored, what HEAD is, which worktrees exist, and the content of a file at a revision. It never
  commits, stages, checks out or moves a ref.

### Refuses

- **System and credential folders.** `ccting init` and `ccting index` refuse your home folder, a parent of it,
  or the filesystem root, unless you pass `--force`. A tool call is refused when its `projectPath` is one of the
  system roots themselves (`/`, `/etc`, `/usr`, `/var`, `/tmp` and the like), or is `~/.ssh`, `~/.gnupg`, `~/.aws`
  or `~/.config` or anything under them.
- **Paths outside the session's repository.** An MCP session answers only for the repository it was launched in
  and that repository's git worktrees or, launched outside git, the launch directory and what is below it. A path
  outside them gets guidance, not results.

### Writes

- **`<project>/.codegraph/`:** the index (`tessera.db` and its search files) and a `.gitignore` that keeps the
  folder out of git.
- **The server's state folder,** `~/.local/state/tessera` (`$XDG_STATE_HOME/tessera` when set) or the absolute
  path in `CODEGRAPH_STATE_DIR`: among other files, the server's lock (`server.pid`), its socket, its log
  (`server.log`), the record of its HTTP port (`http-port`), the builder's log and the build queue.
- **Git hooks, only when you agree.** Where live file watching is unavailable, `ccting init` offers to add a
  block that runs `ccting sync` to the repository's `post-commit`, `post-merge` and `post-checkout` hooks. It is
  written when you accept the offer or pass `--yes`. Existing hook content is kept, and a hook that is not a shell
  script is left alone. This is the only write into a repository's git folder.
- **What `ccting install` places, only when you run it:** the binary at `~/.local/bin/ccting`, a skill file for
  each harness you choose (`skills/tessera/SKILL.md` under `~/.claude`, `~/.agents` or `~/.cursor`, or under the
  project's `.claude` with `--location local`), an MCP entry named `codegraph` in that harness's configuration
  (`~/.claude.json` or the project's `.mcp.json`, `~/.codex/config.toml`, `~/.cursor/mcp.json`), and its own
  record, `install.json`, in `~/.local/state/tessera`. It replaces nothing it did not write, and
  `ccting uninstall` removes only what that record names and still finds as it placed it.

### Runs

- **`git`,** for the reads above.
- **Itself,** as the background server and as the index builder.
- **On macOS, `ps`, `/usr/bin/vm_stat` and `/bin/cp`,** to tell a lock's holder from a later process with the same
  pid, to size the indexing work, and to copy an index between worktrees.
- **On Windows, `taskkill`,** to end a server or a stuck process that will not stop.

### The network

- **The server listens on this machine only, in two places.** A local socket in its state folder, which it makes
  readable and writable by its owner only (on Windows, a named pipe); and TCP on the loopback address
  `127.0.0.1`, where it serves MCP over HTTP at `/mcp`. The port is chosen on first start and recorded in
  `http-port` in the state folder. It never listens on another interface.
- **What the HTTP listener checks.** It refuses a request whose `Host` is not `127.0.0.1`, `localhost` or `[::1]`,
  one whose `Origin` is present and not local, and a `POST` whose `Content-Type` is not `application/json`. Those
  checks are aimed at a web page in your browser reaching the server. It asks for no password or token.
- **`ccting botlink` talks only to this machine.** `--socket` takes a local socket path and `--http` a
  `127.0.0.1` or `localhost` URL; anything else is refused before it connects.
- **One step can reach a remote.** The server's daily maintenance asks git for the release tags of the Moot kit
  repositories recorded when the binary was built (the tags of `origin`, asked from those checkouts). On a
  machine that does not have those checkouts the step reports a failure and the rest of maintenance carries on.
- **Compiled in, not configured.** Ting stores its index through PersistenceKit's SQLite backend.
  PersistenceKit also contains a PostgreSQL backend with TLS support, and that code is part of the binary.
  Ting configures no PostgreSQL connection.

## What this does not defend against

**Your machine is the boundary.** The index and the server's socket belong to your user account. Any process
running as you can read the index files and talk to the server. Ting has no accounts, no tokens and no access
control beyond the repository a session was launched in.

**The loopback port is open to the whole machine.** The HTTP listener on `127.0.0.1` cannot tell one local user
from another, and a client names its own launch directory when it opens a session. On a machine other people log
in to, another account's process can connect to that port and ask about repositories the server's user can read.
If that matters to you, do not run the server on a shared machine.

**The index is as sensitive as the source.** It holds symbol names, signatures, doc comments, file paths and
search text derived from the code. Protect `.codegraph/` as you protect the code it was built from, and do not
commit it.

**Source reaches the agent as written.** The tools return file content verbatim. Ting does not sanitise it. An
agent that indexes a repository it does not trust should treat the returned source as untrusted text, as it would
if it had read the file itself.

**Answers are not proof.** Call edges across files may be bound by name, and one can be wrong. Do not use a
Ting answer as the only evidence that code is unreachable or that a change is safe.

**Hooks run with your privileges.** A git hook Ting installs runs `ccting sync` as you after a commit, merge
or checkout. It runs whichever `ccting` comes first on `PATH`.

**Two tools, two folders.** Ting's server keeps its state in `~/.local/state/tessera`, CodeGraph's in
`~/.codegraph`. Both read `CODEGRAPH_STATE_DIR`, so when it is set for one, give the other a different absolute path.

## Verifying your binary

This is open source. Anyone can build a changed version, and a changed build sees only the machines where someone
chooses to run it. What you can check is that the build you installed is the one this project published.

Each release carries its archives, `checksums.txt` (the SHA-256 sum of every archive) and `checksums.txt.minisig`,
a detached Ed25519 signature of `checksums.txt` made with the project's minisign key. The public key is
[`distribution/minisign.pub`](distribution/minisign.pub), key ID `BC4D1E6ABCB5B788`, and both install scripts
carry the same key inside them, so a key swapped on the download host changes nothing.

**What the install scripts do,** each step stopping the install when it fails:

1. **Signature.** `checksums.txt` is verified against the release key with `minisign`. `install.sh` stops when
   `minisign` is not installed and says how to install it. `install.ps1` fetches `minisign` when it is missing
   (through `winget`, or a download pinned by SHA-256) and stops when it cannot.
2. **Checksum.** The archive's SHA-256 sum is compared with its line in the verified `checksums.txt`.
3. **Code signature.** On macOS, `install.sh` requires a Developer ID signature from Codedaptive's team
   (`G94X5T5GK7`) and Gatekeeper's acceptance before it places the binary. On Windows, `install.ps1` accepts a
   valid Authenticode signature, accepts an unsigned `ccting.exe` on the strength of steps 1 and 2, and stops on a
   signature that is present but invalid.

`install.sh` also refuses an archive with an absolute or `..` member path before it extracts.

**By hand,** with an archive, `checksums.txt` and `checksums.txt.minisig` from one release in a folder:

```bash
minisign -V -p distribution/minisign.pub -m checksums.txt -x checksums.txt.minisig
shasum -a 256 ccting-v0.1.0-macos-arm64.tar.gz    # or sha256sum; compare with that file's line in checksums.txt
codesign --verify --deep --strict ccting           # macOS, on the extracted binary
spctl --assess --type execute ccting               # macOS
```

If the signature or a checksum does not match, the binary is not ours. Nothing in this document applies to it.

A build from source is what you compiled: `make bin-release` on a checkout whose commit you chose.
`ccting --version` prints the commit a binary was built from.

## Reporting a vulnerability

**Do not open a public issue for a security problem.**

Use GitHub's "Report a vulnerability" form under this repository's Security tab, or email
<security@codedaptive.com>.

A useful report names the command or MCP tool involved, the version (`ccting --version`) or commit, the platform,
and enough detail to reproduce what you saw.

## What counts

- Ting reading or returning files outside the project or the session's repository.
- A write outside `.codegraph/`, the state folder, the git hooks and the install items described above.
- A way for a remote party to reach the server, for a web page to make it act, or for another user to reach it
  other than through the loopback port described above.
- A crafted source file, repository layout or ignore file that makes Ting run a command, crash the server or
  corrupt an index.
- An install script accepting an archive that fails a check above.

## What to expect

Ting is maintained on a best-effort basis. We read security reports, work confirmed problems privately, and
disclose once a fix has shipped. There is no bug bounty and no response-time guarantee.

## Supported versions

| Version | Status |
|---|---|
| 0.1.x | The released line. Fixes land on `main` and ship in the next release |
