## #4596 - Persistent model groups

**What was decided**

Model groups are persistent document entities. The entity `Name` is the
stable `ModelGroupN` key. `ModelGroupDef` stores the display label, group
order and ordered member model names.

A model belongs to at most one group. Group membership is the source of
truth. A group has no geometry, transform semantics, stock, CAM source or
operation settings.

The first group has order 0. A new group takes the next free order. Deleting
a group leaves gaps. A new group refuses to overflow `u32`.

Create, rename, complete membership change and delete are undoable app
commands. Browser and MCP writes use these commands. Create and member moves
snapshot every affected group in one history entry. Rename is a second
history entry after the Browser creates a group.

An explicit member add appends at the end of the target group. A complete
member-list write keeps the supplied order. Removing one member preserves
the order of every other member.

Delete group keeps every model. Delete model removes the member in the same
history entry, and undo restores the model at its exact stored index.

Group visibility is Browser view state. `hidden_model_groups` is separate
from individual model visibility. The viewport and model handles use the
combined hidden state. A group never changes operation references or
generated output.

Project load validates every group, label, order and membership before the
first world write. An older reader sees the unknown `model_group` kind and
refuses the file.

The default label equals the generated stable key. A user can rename it.
An explicit Browser disclosure toggles expansion. A normal group-row click
opens the Model Group page and selects only the group.

**Why**

The Browser needs one durable organisation layer without a new geometry
kind. Stable member names already drive operation references and undo.
Stored member lists give deterministic Browser, save and MCP order.

Separate group visibility preserves a member's individual eye state across
group hide and show actions.

**Considered and dropped**

- A per-model group component was dropped. It would duplicate the
  membership owner and make moves harder to undo exactly.
- Group transforms, Z alignment, quantities, copies, arrays, mirroring,
  nesting, group settings and operation overrides were dropped. These
  belong to later #4579 slices.
- Implicit group geometry and CAM-source expansion were dropped. A group
  is not a model.
- Renumbering groups after delete was dropped. Stored orders may have
  gaps and remain stable.
- Mutating individual visibility during a group eye action was dropped.
  It would lose the member's previous visibility state.

**Cost to change later**

Changing the membership owner requires a project migration and a review of
every group command and Browser read. Changing group keys would break
saved files, undo references and MCP clients.

Adding transforms or geometry later requires a separate kind law and must
review rendering, fitting, picking, simulation and posting. That work is
outside this slice.

**Project file version (takeover, 2026-12-02)**

The maintainer decided that a file with a model group must raise the
project version, so that an older build refuses it with the version
refusal and not with a serde error on the unknown kind.

- Chosen: a conditional step, v91 (`MODEL_GROUP_PROJECT_VERSION`). Only a
  file that holds a model group says 91. A file without a group keeps its
  version. This is the same form as the v86, v89 and v90 steps.
- Why 91: v89 (trunnion mount, #3592) and v90 (contour finish, #4303) are
  conditional steps that current builds already read. A compile-time
  assert keeps `PROJECT_VERSION` below 89. A group file at 89 or 90 would
  open in those builds and fail on the unknown kind.
- Dropped: an unconditional step of `PROJECT_VERSION` (88 to 89 is refused
  by the assert; 88 to 91 makes each file of this build unreadable by
  current builds and must fold the v89 and v90 steps into the ladder).
- Compatibility: a file with a group is refused by earlier builds. That is
  a project-file compatibility break for those files.
