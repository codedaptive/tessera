# Tessera

Tessera reads a codebase and answers questions about it: where a symbol is defined, what calls it, what a change would reach, and which tests cover a file. It builds an index of the code once and keeps it current as files change. The command is `ts`; `tessera` is a second name for the same program.

It is a Rust rewrite of CodeGraph, shipped as one binary, built for coding agents: an agent asks Tessera where it would otherwise search text and read files.

Tessera reads and reports. It never changes your code; it writes only its own `.codegraph/` folder, except that `ts init` can install git hooks that keep the index in sync, when you agree to it or pass `--yes`.

## Status

Tessera is being proven against the TypeScript CodeGraph it replaces, answer for answer. Until that is finished, treat it as a preview and keep using CodeGraph for daily work.

## Install

```
make bin-release
```

This builds `tessera` and a `ts` link beside it in the release folder. Put both on your path.

## Use

```
ts init .                 # index a project
ts status                 # what the index holds, and whether it is current
ts query <text>           # find symbols
ts node <name>            # one symbol's source, with who calls it and what it calls
ts callers <symbol>
ts callees <symbol>
ts impact <symbol>        # what is affected by changing it
ts affected <files...>    # the tests that cover changed files
ts explore <question>     # the relevant symbols' source and call paths in one answer
ts help [command]
```

More commands:

| Command | What it answers |
|---|---|
| `ts implementations <symbol>` | The types that implement or extend it |
| `ts grep <pattern>` | Text matches, grouped under the symbol that encloses each |
| `ts blast` | The symbols and files that depend on the lines changed since a base ref |
| `ts orphans` | Symbols added since a base ref that nothing uses |
| `ts suspects` | Call edges bound by name only, ranked by how likely each is wrong |
| `ts cycles` | Circular imports between files |
| `ts files` | The project's files, from the index |
| `ts checkpoint` | The git state the index reflects, and whether it is fresh |
| `ts sync`, `ts index` | Bring the index up to date, or rebuild it |

The same answers are served to an agent as MCP tools, under the names `codegraph_explore`, `codegraph_node`, `codegraph_callers` and the rest.

The index lives in a `.codegraph/` folder in the project. The folder carries its own `.gitignore`, so git leaves it out.

## With Mortar and Temperare

Tessera reads the code, Mortar writes its history, and Temperare checks it. Each one works alone.

- Temperare can ask Tessera the questions its rules need the code graph for.
- Tessera needs nothing from either.

## Working on Tessera

Read `docs/MISSION-tessera-2026-10-30.md` first, then `docs/CHARTER-small-code-files-2026-10-30.md`. The parsing kernel under `kernel/` is upstream's and is used unchanged.
