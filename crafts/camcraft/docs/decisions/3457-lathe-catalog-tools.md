## #3457 - Lathe catalog tool materials and TN-1600-0R8 default speed

**Decided.**
1. Set `"rpm": 2500.0` on `TN-1600-0R8` in `assets/tools/catalog.json`. Update the six affected lathe `.nc` golden files and rebuild the three affected `examples/catalog/turning/` cases (`taper-finish`, `contour-finishes`, `cone-thread`) for `2500` rpm.
2. Add `"tool_material": "carbide"` to all five lathe catalog entries (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60`, `TD-1732-60`). Keep the `#891` rule that `suggest_cutting_data` does not tabulate `ToolKind::Thread` (`TD-0866-60` and `TD-1732-60`), because threading operations run at constant spindle speed (`G97`) and pitch-fixed feed.

**Why.**
1. The shipped `Tormach 15L Slant-PRO` has a `2500` rpm spindle ceiling (`tormach-15l-slant-pro.mch`). Storing `2500.0` on `TN-1600-0R8` keeps catalog tool data honest and lets a `Facing` operation post without silently mutating tool speed inside `CreateOperation`.
2. Setting `"tool_material": "carbide"` on all five lathe inserts lets `suggest_cutting_data` answer for the tabulated turning and grooving tools (`TN-1600-0R8`, `GT-0200`, `GT-0300`) while threading keeps `#891`'s constant-rpm scope (`"the cutting-data table does not speak for a threading insert"`).

**Considered and dropped.**
1. Clamping tool rpm silently on operation creation (`CreateOperation`). This hides machine speed limits and adds new command logic outside `effort:low`.
2. Adding synthetic threading speeds and feeds to `cutting_turn.rs`. This breaks `#891`'s constant-rpm threading rule and exceeds `effort:low`.

**Cost to change.**
Revert the `TN-1600-0R8` `rpm` value in `assets/tools/catalog.json` and regenerate the affected `.nc` golden files and turning example cases.
