# Mission: Tessera

Bob's decisions, 2026-10-30. Contains only those.

## What

Tessera is a full Rust rewrite of CodeGraph. It gets us off Node, and gives us a fast, reliable, deterministic coding tool for agents that we control.

Not part of this mission: the later Swift port, which will share the same parsing kernel, and folding Tessera into Forge.

## Who and where

- **Team:** team-tessera. team-codegraph keeps maintaining the TypeScript CodeGraph fork.
- **Repo:** `codedaptive/tessera`.
- **Built with** the current TypeScript CodeGraph fork, once it meets `SPEC-codegraph-server-2026-10-30.md` and has the placement report.

## How the code is written

All new code follows `CHARTER-small-code-files-2026-10-30.md`.

## What it must match

1. **The current TypeScript fork:**
   - the same MCP tools, CLI commands and output text;
   - our additions: grep, blast, orphans, suspects, `--fresh`, the worktree lifecycle, and botLink, the one-shot command path for cloud sandbox agents that cannot hold an MCP connection (R-4);
   - the server spec, `SPEC-codegraph-server-2026-10-30.md`.
2. **Languages:** everything CodeGraph supports.
3. **The database:** Tessera's own format, built on PersistenceKit; it need not read or write CodeGraph's index files (Bob, 2026-10-31, R-2).

## What it's built from

1. **The parsing kernel:** a git subtree of upstream's `codegraph-kernel/`.
   - It's used unchanged, with its MIT license and attribution.
   - Our own Rust entry point replaces its Node layer (`napi`).
   - Its grammar version pins stay as upstream has them.
   - A fix to a parser goes upstream as a pull request, not into our copy.
2. **Moot:**
   - **PersistenceKit, QueueKit and CorpusKit:** used as they are, from the published Moot library repos (`moot-system`, `moot-memory` under `~/devlop/published-moot-libs`), at their current release (Bob, 2026-10-31, R-3). Until Moot publishes what Tessera uses, all of them, with the convergence-kit patch, come from one pinned mootx01-ee develop/1.1.x commit instead (Bob, 2026-11-17, R-29). They move together because they share PersistenceKit's types (S-181).
   - **AriaMcpKit:** not used directly. It's the starting point for a new MCP server written to the small-files charter.

## Beyond the fork

- **Shallow kits** (Bob, 2026-11-17; `~/dev_docs/forge-design/13-TO-TOOLS-deep-modules.md`, section "Tessera"). A kit is a crate or a package. Tessera reports, per kit, each exported symbol and the other kits that use it, and names one that no other kit uses. It also reports each kit's count of exported symbols beside the count used by another kit, so a kit's interface can be watched over time. Tessera reports; it judges nothing and refuses nothing. It stays outside Done: that is the note's default (`:53`), which the designer keeps (S-178).
- **What a test reaches** (Bob, 2026-11-17, #12831 and #12916; the same note, section "The tests of a deep kit"). For a test, Tessera reports whether the code it reaches touches git, a file, a process, the clock, the network or the environment. It follows the calls into other kits, and for each kit reached it says whether the test used only what that kit exports. Bob approved "pure" as the line between a ZUT and a ZIT, and ruled that a ZUT may also use the pure exports of a kit below its own; this is the fact a script needs to check both. Tessera reports; it sorts no test. It stays outside Done: Done is a closed list (S-148), only Bob adds to it (S-175, S-184), and he has not added this (S-184).
- **Install** (Bob, 2026-11-18, R-30). `tessera install` and `tessera uninstall`, on the contract Tessera, Mortar and Temperare share, modelled on `mootx01 install`: `SPEC-install-2026-11-18.md`. It replaces the fork's installer. It stays outside Done (S-193).

## Left out

The UI (`ui/`, `ui-server/`), the fork's installer, upgrade and telemetry. Tessera is an agent tool and ships as one binary; it installs itself as `SPEC-install-2026-11-18.md` says (R-30).

## Done

1. **Same answers:** Tessera and the TypeScript fork index mootx01-ce at a pinned commit, and every tool's answer matches.
2. **Same behaviour on changing code:** sync after edits, worktree copies, idle close and the builder queue are tested with scripted edits and worktrees on a throwaway clone. The same script runs against both tools, and the results match.
3. **Every language:** each language CodeGraph supports passes the fork's own tests for it and matches the fork on a pinned public sample repo, as R-5 says.
4. **Faster than the fork:** a cold index of mootx01-ce takes less wall time than the fork's, both run back to back on the same clone and machine (Bob, 2026-11-17: "If the python version can do it fast the rust version can do it faster; if it doesn't you did it wrong"; S-175).
5. When all four pass, Tessera replaces the TypeScript fork.
