# 0078. Ignored paths are never `not-indexed`

- Date of the decision: 2026-12-10
- Decided by: Bob, 2026-12-10, answering question `rule46-ignored-folder-d` (creator #25146): "(b). A folder ignored
  as a whole, whether by Ting's built-in patterns, the repo's .gitignore or the exclude list, counts as data and never
  makes an answer incomplete. Rule 46's not-indexed count is only files the index tried and failed to index (parse
  failure, over the size limit, an unsupported language), never files it was told to skip."
- Amends: 0077.

## What changed in the spec

- Rule 46, `not-indexed`: the clause "paths the index ignores" is gone; "files over the size limit" is named.
- Every ignored path, file or folder, whatever matched it, counts as data in `completeness.dataFiles`.

## Why

- Bob: "most repos' own .gitignore lists dist/, build/, .venv/, vendor/ and coverage/, so (d) brings back the same
  false 'incomplete' on nearly every Python and JS repo, and Xiu then refuses renames there. A repo that ignores a
  folder with real callers takes it out of its ignore list."
- The designer had recommended (d): built-in patterns as data, the user's ignores as source. Bob chose (b).
