## #5098 - Refuse a stated feed-start height on kinds that do not read it

**What was decided.** Every operation kind with `links` other than `2D Contour`
and `2D Pocket` refuses a stated (non-`Auto`) `feed_start` by name when the
command is made (`crates/app/src/operation/types/links.rs` and
`crates/app/src/operation/types/sane.rs`). `OpParams::reads_feed_start`
defines the allow-list (`Contour` and `Pocket`) once, and
`OpParams::feed_start_refusal` and `OpParams::generation_links` both call it.
The refusal names the operation kind and `feed-start`, and tells the caller to
set it to `Auto`. Default `FeedStart::Auto` stays accepted on all kinds.

**Why.** Only `2D Contour` and `2D Pocket` read `links.approach.feed_start`
(`generation_links` resets it to `Auto` for all other kinds, and `motion` uses
`with_links` outside those two). Before this change, MCP `add_operation` and
`edit_operation` accepted a stated height on `3D Pocket`, `2D Adaptive`,
`2D Offset`, `Circular`, `Slot`, `Bore`, `Rotary Offset`, and
`Multi-Axis Rough`. They stored an unused value without telling the operator.

**What was considered and dropped.**

- Make the other kinds read `feed_start` at their plunges with
  `FeedStart::rapid_stop`: dropped for now because each kind has different
  entry and link rules (for example 3D roughing and helical bores) that need
  separate verification and path tests.

**Cost to change later.** To let another kind honor `feed_start`, wire
`FeedStart::rapid_stop` in its generator, add the variant to
`OpParams::reads_feed_start` in `crates/app/src/operation/types/links.rs`,
and show `feed_start_group` on its UI lead page.

**Load door (review fix).** v0.29.0 accepted a stated `feed_start` on the
non-reading kinds and saved it, so the refusal must not reach project load.
The load reads such a value as `Auto` before validation
(`crates/app/src/project/feed_start_settle.rs`, any file version) and adds a
load note that names the operation. Generation does not change, because
`generation_links` already used `Auto`, and the next save writes no key.
Dropped: keep the stated value on load and skip only the refusal in
`validate.rs`. Each later edit of that operation would then be refused, and
the UI shows no feed-start group on these kinds to set it back to `Auto`.
