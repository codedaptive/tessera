# 0065. `inline-check`: lone statements, unit literals, splats and `global`

- Date of the decision: 2026-12-07
- Decided by: the designer, from server spec rule 64 and the Xiu contract (`SPEC-ting-xiu.md`, C3; `ACCEPT-xiu.md`,
  A21 and A22), while Bob was away. Asked by extract (#20821) from its build of rule 64's parse facts (squash
  nysvnzwo). Extract's picks stand on 1 to 3. On 4 the designer chose the reading extract had built.

## What changed in the spec

`SPEC-codegraph-server-2026-10-30.md`, rule 64:

1. Reason 6, `not-single-statement`, also applies when the body's one statement is not an expression.
   - These are not expressions: Python's `pass`, `raise`, `assert`, `del` and `import`; its compound statements; a
     Rust item declared in the body; and a bare `return`.
   - Rust's `if`, `match`, `loop`, `while`, `for` and blocks are expressions.
2. Reason 5: Rust's `()` and Python's `...`, `None`, `True` and `False` are literals, so they have no side effects.
3. Reason 5: a Python splat (`*xs`, `**kw`) or keyword argument has side effects only when the expression it holds
   does.
4. Reason 3: Python's `global` counts as `captures` in any function, nested or not.

## Why

1. `inlinable: true` gives `body`, which rule 64 defines as the one expression the function returns or its one
   expression statement. A body that is one statement but no expression has nothing to give there. Of the contract's
   closed reasons, `not-single-statement` is the one that says so. Xiu inlines one-expression functions (A21). A
   Python `for` or `raise` cannot stand where a call stands in `y = f(x)`. A bare `return` returns nothing to stand
   there, and in Rust it would return from the caller.
2. A literal is a value written out. `()`, `...`, `None`, `True` and `False` are exactly that, whatever node kind the
   grammar gives them.
3. A splat or a keyword is the "operator applied to these" that reason 5 already clears, applied to the expression
   it holds. `*xs` evaluates `xs` and nothing more; `*f()` makes a call. Counting every splat free would miss the
   call.
4. `global` ties a name to the module's scope by a declaration in the body. A one-expression body leaves that
   declaration behind, so at the call site the name binds in the caller's scope instead. That is the surrounding-scope
   hazard A22 names as capturing. It holds whether or not the function is nested. The answer is `inlinable: false`
   either way, since a `global` declaration is itself a statement. This choice only gives the true reason instead of
   `not-single-statement`.

## Addendum (extract #20848, same day)

The list of statements that are not expressions also names a Python assignment (`=`, augmented or annotated), a
Python `global` or `nonlocal`, and a Rust `let`, for the same reason as 1. None can stand where a call stands. When
an earlier reason also applies, that reason is the one given: `let` answers `defer`, and `global` and `nonlocal`
answer `captures`.

## Consequences

- Extract changes rows 1 and 2, and row 3 for splats holding a call. Row 4 stays as built.
- For Bob's review: the four readings above.
