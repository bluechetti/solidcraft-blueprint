## #4666 (#3517, #3518) - 2D Contour fails closed on empty normalized hulls and unreadable sections

**Decided (unattended):**

- **Empty normalized exterior hull (#3517):** `contour_exterior::bound` returns `None` whenever `Region::new` normalizes the projected XY hull to an empty region (`region.is_empty()`), and `contour_exterior::clear` fails closed (`false`) on an empty hull or non-finite clearance `need`. Section checks stay in charge whenever the broad-phase hull proof is unavailable.
- **Unreadable sections across all 2D Contour paths (#3518, #4666):** refuse with a named error (`GenError::Model` for open, non-manifold or holed slice failures; `GenError::Invalid` otherwise) instead of returning an "incomplete" partial toolpath.
  - `contour_depth::ladder_in` skips floor search and records a "cannot be sectioned" diagnostic when `unread_at` returns `Some`, so no contour path emits `"the part is solid below it"` or `"meets the part at its first level"` for a slice failure.
  - One shared guard (`contour_depth_law`: `unread_error`, `check_band_unread`, `picked_law`) covers picked contours (including when `local_top` is `None` or above the requested levels), non-picked part contours (`contour_on_part`, `contour_on_bodies`, avoid variants, and `contour_whole_bodies*` with `Side::Inside`), and whole-model contours (`contour_whole`, `contour_whole_reach`).
- **Fixture (#3518):** keep `sign_plate_3443.json` for its existing #3443 test (`outside_sign_plate_reaches_bottom_with_four_tabs`), and pin the new unreadable-section tests with synthetic minimal box meshes plus one open triangle. Commit `7dc6212ce` (#4732) already fixed the `shadow_above` self-crossings on `sign_plate_3443.json`, so that mesh no longer produces unreadable sections on `main`.

**Why:** Prime Directive (never pass a gouge check open, never emit a partial or subtly wrong toolpath on an unproven section, and never claim the part is solid when slicing failed). Refusal matches the existing policy in `contour_whole::check_unread` and `contour_depth::picked_law`.

**Dropped:**

- Marking whole-model or part contours "incomplete" with a partial toolpath and a truthful note. That would leave callers and post gates handling an unproven cut and diverge from `check_unread` and `picked_law`.
- Replacing `sign_plate_3443.json` in place, which would drop the existing #3443 regression geometry (`outside_sign_plate_reaches_bottom_with_four_tabs`).

**Cost to change later:** Low. All unread-section classification and refusals live in `crates/motion/src/machining2d/contour_depth_law.rs`, and the empty-hull guard lives in `crates/motion/src/machining2d/contour_exterior.rs`.
