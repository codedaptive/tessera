# The parsing kernel (`kernel/`)

Owned by the orchestrator. The mission's decisions on the kernel: git subtree of upstream's `codegraph-kernel/`, used
unchanged, with its MIT license and attribution; our own Rust entry point replaces its Node layer; grammar pins stay as
upstream has them; a parser fix goes upstream as a pull request. One fix is carried ahead of upstream (Provenance);
nothing else in `kernel/` differs from upstream.

## Provenance

- Upstream: <https://github.com/colbymchenry/codegraph>, directory `codegraph-kernel/`.
- At upstream `main` `f72c9d2efb14454ff4f9fd7b8460abd82f19a287` (2026-11-01). First taken at
  `2008e2f33fba48c07d3f08baad519015ba80bce1` (2026-10-30), by `git subtree split --prefix=codegraph-kernel` and
  `git subtree add --prefix=kernel --squash`. Brought to `f72c9d2e` by applying upstream's `codegraph-kernel/src`
  diff `2008e2f3..f72c9d2e` (a0174cee, c3443661: `src/ccpp/mod.rs` and `src/java.rs`). Those two files now match
  upstream byte for byte, and nothing else under `codegraph-kernel/` changed between the two commits.
- One fix ahead of upstream: team-codegraph's col16 cache, commit `733658a9` on codedaptive/codegraph `ours`, taken
  byte for byte (`kernel/src/col16_cache.rs` new; `textutil.rs` calls it from `line_starts` and `col16`; `lib.rs`
  declares the module). It makes UTF-16 column lookup linear on long single-line files (minified JS was quadratic,
  the D5 first-parse stall); columns are unchanged. Bob agreed it through the designer (2026-11-27); team-codegraph
  carries it upstream as a pull request. When upstream takes it, the next subtree pull replaces it and this bullet goes.
- To take a newer upstream: split again from the new upstream commit and `git subtree pull --prefix=kernel --squash`;
  update the sha above in the same commit.

## How it is compiled

Upstream's `lib.rs` is the Node layer (napi), so `kernel/src/lib.rs` is not compiled. The crate root `src/lib.rs`
takes its place: it mounts every other kernel module straight from `kernel/src/` (the modules call each other as
`crate::<module>`, so they sit at the crate root, `col16_cache` included) and defines the `stack_guard!` macro. `build.rs` compiles the five
grammars the kernel vendors as C, as `kernel/build.rs` does, without its napi line. The dependency lines in
`Cargo.toml` are upstream's from `kernel/Cargo.toml`, napi left out; `Cargo.lock` started from `kernel/Cargo.lock`.
`src/extract` is the entry point to the mounted modules (upstream's `extract_file` is the model).

## License and attribution

The kernel is Copyright (c) 2026 Colby Mchenry, MIT licensed. Its vendored grammars carry their own `LICENSE` files
under `kernel/grammars/<name>/`. The upstream license text, as shipped at the commit above:

    MIT License

    Copyright (c) 2026 Colby Mchenry

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.

## Known difference from the TypeScript fork

The fork's kernel (`codegraph-kernel/` on `ours`) differs from this one: it has fork-only Swift and Rust changes and
lacks newer upstream fixes. The fork ships no kernel `.node`, so its extraction is the wasm/TypeScript path. Parity
records the languages where answers differ because of this. See `design/Orc-Tessera/ledger/reports/` (Q1). The col16
cache fix is in both.
