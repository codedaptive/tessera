---
name: tessera
description: Code intelligence for the current repository through Tessera. Use it before reading or searching files to find a symbol's source, its callers and callees, what a change would affect, or the code relevant to a question, in one call.
---

# Tessera

Tessera keeps an index of a project's symbols and the calls, imports and references between them. Index a project once with `{program} init` in its root; the index then follows changes.

## MCP tools (server `codegraph`)

- `codegraph_explore`: the source of the symbols relevant to a question or a list of names, with the call paths between them. Start here.
- `codegraph_node`: one symbol's source with its callers and callees, or a file's lines.
- `codegraph_search`: find symbols by name.
- `codegraph_callers`, `codegraph_callees`: who calls a symbol, and what it calls.
- `codegraph_impact`: what changing a symbol would reach.
- `codegraph_files`, `codegraph_status`: the indexed files, and the index's state.

Pass the project's root as `projectPath` on every call.

## Command line

`{program} explore "<names or question>"`, `{program} node <symbol>`, `{program} callers <symbol>`, `{program} impact <symbol>`, `{program} status`, `{program} sync`. `{program} --help` lists the public commands.
