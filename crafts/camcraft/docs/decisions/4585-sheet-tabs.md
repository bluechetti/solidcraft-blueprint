## #4585 - Shared holding tabs for plasma, laser and waterjet

**What was decided**

1. **One tab engine in `motion::sheet`.** `waterjet/tabs.rs` moved to
   `sheet/tabs.rs` without a change of behaviour. `sheet/tabs_auto.rs` is
   new. `waterjet::JetTabs` is now a name for `sheet::tabs::SheetTabs`.
   The laser profile rides the waterjet generator, so it gets each new
   field with no laser code.
2. **Automatic tabs by count or by spacing.** A count lays that many tabs
   on a contour. A spacing lays `ceil(ring length / spacing)` tabs. The
   tabs are spread evenly by arc length on the kerf ring. The first ideal
   place is the middle of the longest segment of the ring. A spacing is a
   bound (PR #5079 review): after the corner slide, no stretch of cut
   between two gaps is longer than the spacing. If one is longer, the
   generator lays one more tab and tries again, up to the tab limit. Then
   it refuses by name.
3. **Corner avoidance is a slide inside the tab's own share of the ring.**
   A sharp corner is a vertex of the part contour that turns the cut by
   30 degrees or more. A gap stays its half width plus one kerf width away
   from each sharp corner, and clear of each manual tab. A tab moves from
   its ideal place only inside its own share (pitch / 2 less the gap). So
   two automatic tabs never meet. A tab that finds no place is refused by
   name. It is never laid on a corner.
4. **Automatic tabs go on outer contours only.** A hole takes automatic
   tabs only through an override.
5. **A per-contour override is a point.** The closed contour nearest
   `near` takes its own automatic tabs, or none. This is the same way a
   manual tab finds its contour. Two overrides on one contour are refused.
6. **Plasma: one torch span for each stretch.** A tabbed plasma contour is
   cut as the stretches between its gaps. The torch goes out at each tab.
   Each stretch has straight leads, as the waterjet stretches have. The
   stretches are cut in the order of travel, so each hop crosses one tab.
7. **Each stretch carries a tab mark, and the record permits a repeat of
   a contour id only for marked stretches.** `cl::TorchSpan` has a new
   field `tabbed`. The `.cl` text writes it as the word `TAB` on the
   `; TORCH ON` line. The project file writes `tabbed: true` and omits the
   key when it is false. So an untabbed cut keeps its text and file bytes,
   and an older file reads unchanged. `cl::PlasmaCut::is_sane` refuses a
   mark on an `Open` span or a small hole. It accepts a repeat of an id
   only when the span immediately before has the same id, role and
   parent, and both spans have the mark. The mark is necessary (PR #5079
   review): one tab leaves one stretch, so a count of spans cannot show
   that the contour is held.
8. **The plasma laws read a tabbed contour as one cut that is not free.**
   `sim::verify::plasma` reads the mark. It joins the consecutive marked
   spans of one id into one cut with `tabbed: true`, also when there is
   only one span. Its path goes through each stretch and back to the first
   point, so the cut has a ring for the nesting, cut-order and crossing
   laws. The tip-up law does not judge a tabbed contour: the tabs hold it.
   An unmarked span that does not close is still refused as before.
9. **Refusals by name on plasma.** A tab on a hole that the small-hole
   rule cuts is refused. A start or exit pick on a tabbed contour is
   refused. Under control compensation a tabbed contour uses the
   computer's offset and the notes say so, as a small hole does.
10. **The path rules read a stretch as an open run.** The rules get the
    part contour under each stretch (`sheet::tabs::under`). Each corner is
    found one time, on the stretch that passes it.
11. **Additive file words and stamps.** `tabs.auto` and `tabs.overrides`
    are absent when not set. A plasma op without tabs writes no `tabs`
    key and keeps its stamp. A waterjet or laser op with manual tabs only
    keeps its stamp bytes.
12. **A tabbed plasma contour enters through the door of each closed
    contour** (maintainer decision of 2026-12-02 on PR #5079, after the
    lead plan #4586 merged). `plasma::emit::plan_closed` plans a contour
    with tabs and a contour without them. The stretches go through
    `plasma::seat::Seat`, as a whole contour does.
    - An edge start on a hole is refused in the same words, with tabs or
      without them.
    - Under an edge start, each stretch starts off the plate edge on its
      own. A stretch with no clear straight path from the plate edge to
      its start is refused by name. A cut with no plate outline is
      refused in the same words as an untabbed cut.
    - The lead override of the contour gives each stretch its lead
      lengths and styles. A style that leans to the gap (the arc, the
      tangent, an angle below 90 degrees) is laid square to the cut. The
      notes say so for a tangent or angled style.
    - The corner start is not used on a tabbed contour, because each
      stretch starts beside its tab. The notes say so.
    - The bridge law walks out past the longest lead that the cut lays:
      the operation's leads, each override, and the straight lead of
      each edge start.

**Why**

- One entry rule keeps the edge-start checks of #4586 for each pierce. A
  stretch that pierced the plate under an edge start would be the pierce
  that the user switched off for a plate above the pierce capacity.
- The issue asks for one engine, automatic spacing with corner avoidance,
  manual tabs, per-contour overrides and the bridge law on all three
  cuts.
- A tab on a corner is hard to break off and marks the part. A refusal by
  name is better than a tab in a bad place (Prime Directive).
- The plasma post strikes the torch from the torch spans. One span for
  each stretch needs no new post record and no new `.cps` hook.
- The plasma laws must not say that a tabbed part is cut free. A tip-up
  warning on a tabbed part is false, and the user then learns to ignore
  the warning.

**Considered and dropped**

- Refusal of each edge start on a tabbed contour. Dropped: the maintainer
  asked for one entry rule, and a stretch that faces the plate edge can
  start there safely.
- One edge-start lead for the first stretch only, and a pierce for each
  other stretch. Dropped: it pierces the plate under an edge start with
  no word to the user.
- Tangent and arc leads on a stretch, judged by the bridge law only.
  Dropped: a short lead along the cut makes the tab narrower than its
  stated width, and the bridge law accepts that.

- A new record type for a tabbed contour (a list of gaps beside the torch
  spans). Dropped: the post needs a second source for torch on and off.
  The one `TAB` word on the span is a smaller, additive change.
- Close any single unclosed outline span in the plasma laws. Dropped: it
  removes the refusal of a closed contour that does not close, which is a
  safety check on a malformed record.
- The `TAB` word in the post's torch record lines. Dropped: the post
  needs only torch on and off, and the posted output stays the same.
- A spacing as an exact pitch (the old reading). Dropped: the corner
  slide can then leave more cut between two tabs than the user asked for.
- Stretches as `Open` torch spans with new ids. Dropped: a hole inside a
  tabbed outline then has no parent, and the plasma laws refuse an inner
  contour without a parent.
- Refusal of path rules together with tabs. Dropped: corner slowdown on a
  tabbed part is a usual case. The open-run reading needs no change in
  the rules code.
- Move a tab to the next share of the ring when its own share has no
  place. Dropped: two tabs can then be near each other and a long edge
  can have none. The refusal names the tab and says what to change.
- Automatic tabs on holes by default. Dropped: a slug is waste. A user
  who wants to hold a slug states an override.
- The same reorder of stretches in the waterjet generator. Dropped for
  this PR: it moves the recorded waterjet golden for no safety gain. The
  plasma generator is new, so it has the better order from the start.

**What it would cost to change later**

- Edge-started stretches slit the skeleton one time for each stretch.
  With two or more tabs, the plate around the part is then in pieces
  that the tabs join through the part. The bridge law judges each bridge
  strip, not the skeleton as a whole. A law for the skeleton needs the
  plate outline in `sheet::tabs::bridges_hold`.

- The 30 degree corner threshold and the one-kerf-width clearance are
  constants in `sheet/tabs_auto.rs`. A change moves automatic tab
  positions, and so the stamp-less geometry of saved cuts on the next
  generate. It moves no file format.
- An override that names a contour by an entity, not by a point, needs a
  new file word. The point form can stay beside it.
- The hops over the tabs of a tabbed plasma contour are not judged by the
  tip-up law. They start and end in the waste beside one tab. If a law
  for them is wanted, `PlasmaProgram` needs the hops as a list.
