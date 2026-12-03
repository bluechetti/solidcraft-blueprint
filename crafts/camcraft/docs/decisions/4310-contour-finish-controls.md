## #4310 - 2D Contour finish controls on the operation page

**Decided.**

- Passes has one switch row, `Finish in this operation`. Off holds no
  finish record and draws no finish field. On writes
  `ContourFinish::DEFAULT` (0.25 mm, one finishing pass, no spring pass)
  and draws `Finish allowance`, `Finishing passes` and `Spring passes`.
- Each enable starts from the defaults. The page does not remember the
  values of a sequence that the operator switched off.
- The two count fields are bounded by the core constants
  (`MAX_FINISH_PASSES`, `MAX_CONTOUR_SPRING_PASSES`): 1 to 64 and 0 to 4.
  A typed value outside the range stops at the limit.
- The allowance field has no bound in the page. The command refuses a
  bad allowance by name on Apply, as it does for MCP.
- Feeds has one switch row, `Override finish feed`. On copies the Feed of
  the draft at that moment into `finish_feed` and draws `Finish feed`.
  Off writes `None`. The row does not read the finish sequence, so an
  override stays in the operation while the sequence is off.
- The rows edit the page draft only. Apply sends the draft through
  `EditOperationParams`: one history entry, with undo and redo. The page
  adds no command and no validation of its own.
- The rows are in a new module, `contour_finish_rows.rs`.
  `mill2d_page.rs` is above the 400-line limit, and this change does not
  make it longer.

**Why.** The issue names the labels, the defaults and the feed copy rule.
The core (#4303) already owns the limits and the refusals, so the page
uses its constants and its command door. One door keeps the page and MCP
equal: a test compares the parameters of a page edit with those of the
same MCP edit.

**Dropped.**

- A collapsible group with a header switch (as `Rest machining`). The
  issue asks for a control with the name `Finish in this operation`, and
  a plain switch row has that name as its caption.
- `auto_opt` for the feed override. Its box means "inherit" when it is
  set. The issue asks for a box that means "override" when it is set.
- A dimmed `Finish feed` row while the override is off. It adds a row
  that shows no value of the operation.
- A page-side clamp of the allowance. A second rule in the page could
  differ from the rule of the command.
- A memory of the last finish values across off and on. The issue gives
  fixed start values for each enable.

**Cost to change later.** The rows are one module with two functions. A
different layout changes that module and the tests in
`crates/ui/src/egui_app/tests/contour_finish.rs` only.
