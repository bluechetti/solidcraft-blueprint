## #3094 - Keep FirstTraverseUnderTable and FirstTraverseLow independent when no plane is clear

**What was decided** (taken unattended; the maintainer can change it):

1. Keep `FirstTraverseUnderTable` and `FirstTraverseLow` independent in
   `crates/app/src/operation/first_traverse.rs` (`judge`). When the
   down-pointing table limit stands under the stock or fixture top along
   the tool axis (`limit < stock_top`), no clearance plane is clear:
   - For `limit < plane < stock_top`, both verdicts stand together in
     `warnings` (`FirstTraverseUnderTable` to lower, `FirstTraverseLow` to
     raise).
   - For `plane >= stock_top`, only `FirstTraverseUnderTable` shows. Once
     the user lowers the plane to or under `limit`, `FirstTraverseLow`
     shows. Every plane in `[ -inf, +inf ]` blocks the post.
2. Align the wording of item 3 of `#3081` here (item 3 in `RECOMMENDED.md`
   is historical cut output, and issue branches never edit
   `RECOMMENDED.md`), and document the three regimes in `judge` and in a
   pinning test in `crates/app/tests/first_traverse_table.rs`.

**Why:**

- Both states already block posting, so no unsafe program can pass.
- `FirstTraverseLow` states `"under the <stock|fixture> top at ... - raise
  the clearance height by at least <top - height> mm"`. Emitting it when
  `plane >= stock_top` would report a false comparison and a negative
  raise.

**Considered and dropped:**

- Adding a third `Warning` variant (e.g. "no plane is clear"): changes the
  serialized project-cache `Warning` enum, UI fold keys, MCP `finding`,
  and operation stamps when the existing two verdicts already refuse
  every clearance height.
- Editing `RECOMMENDED.md` directly on this issue branch: prohibited by
  `docs/decisions/README.md`.

**Cost to change later:** low. One branch in
`operation::first_traverse::judge` if a dedicated combined `Warning`
variant is added later.
