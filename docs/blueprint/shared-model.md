# The shared model: Design to Simulate, Manufacture and Electronics

Status: built for Simulate (FieldCraft), Manufacture (CamCraft) and Electronics (PCBCraft) in
BluePrint Edition.

RFC 0001 (`docs/rfcs/0001-craft-bridge.md`) plans a bridge between separate apps through an
exchange file. BluePrint Edition runs the Crafts in SolidCraft's own process, on the same kernel
crates (the workspace's `[patch]` points them at `crates/kernel`), so the bridge doesn't need a
file. The design's evaluated B-rep is handed over in memory. The rest of the RFC still applies:
permanent ids, a link record, change detection by content hash, and the §4 re-resolution outcomes.

## Data flow

```
SolidCraft Design                                   FieldCraft (Simulate workspace)
-----------------                                   -------------------------------
browser body/part  --"Simulate"-->  craft.simulate
                                   (crates/ui-egui/src/craft_link.rs)
  ModelBody { body: kernel::Body, feature }  --+
  naming::face_names / face_name_exact /       |  Outgoing { bodies, aliases, DesignLink }
          face_aliases (per B-rep face)        |
  doc.metadata["org.solidcraft.blueprint"]     |
          .design_id                           v
                                   next Simulate frame:
                                   session.link_inbox = Delivery
                                   run("geometry.link", {model: keep|new})
                                       linked_design()   (fieldcraft-geometry/linked.rs)
                                       re-resolve picks  (fieldcraft-engine/cmd/link.rs)
                                       sources.link = DesignLink   (saved in the study)
                                   remesh with FieldCraft's mesher (mesh_history())
```

Nothing is written to disk to hand bodies over. The B-rep is cloned, which shares its geometry.
FieldCraft tessellates and meshes it with its own mesher, just as it does a design it opens from a
file.

## Ids

| What | Id | Where it lives |
|---|---|---|
| Design | `design_id`: 16 random bytes in hex, made on the first send | the design's metadata, key `org.solidcraft.blueprint` (`{"design_id": …}`), saved in the `.sc`. One undo step, `document.metadata.set` |
| Body | name, plus the feature that made it (`ModelBody.feature`) | `DesignLink.bodies[]` |
| Face | SolidCraft's persistent face name (`F12:top`, `F12:side#2`), with `exact` and aliases | FieldCraft `GeometryRef { body, entity: Face(name) }` in sets |
| Revision | `Session::revision` of the design when taken (opaque) | `DesignLink.revision` |
| Content | SHA-256 of each linked body's native encoding and its face names, in order | `DesignLink.hash` |
| Path | the design file's path when taken, a hint only | `DesignLink.path` |

The study's link (`fieldcraft-io` `link::DesignLink`) is saved in the study's `geometry.link`
field. A linked study keeps no design file (`geometry.design` is empty): its geometry comes from
the link.

A body renamed in Design is found by its feature. The study keeps its own name for it, so its
picks still resolve.

## Update trigger

1. Whenever the source design's revision changes and Simulate is shown, the linked bodies' hash
   is computed again. A different hash means the design changed. Edits to other bodies, metadata,
   view or selection leave the hash alone.
2. When it changes, Simulate shows **Design changed: update geometry** with an **Update** button.
   With FieldCraft's setting *Update automatically* (`Prefs.link_auto_update`) on, the update
   runs by itself.
3. An update never starts while FieldCraft is busy (meshing or solving: `ModelApp::busy()`). It
   waits until the job ends. A solve started after the design changed still runs on the geometry
   it has, and the banner stays up.
4. When the study is opened again (from a file, or after Simulate was closed), it is linked again
   as soon as the design with that `design_id` is open in any tab. If no open tab has it, the
   strip says so and offers **Open design** at the path hint.

## Re-resolution (RFC 0001 §4)

`geometry.link` with `model: keep` resolves each face reference the model has on a linked body,
in this order:

| Outcome | Test | What happens |
|---|---|---|
| exact | the name is a face of the body, and its `exact` flag is set | the pick stays |
| by geometry | the name is there but `exact: false` (SolidCraft named it from geometry), or `names::reconcile` found it where the mesh lies | the pick stays, flagged *check this* |
| split | no face has the name, but pieces do (`strip_piece(piece) == name`) | sets take every piece, flagged |
| merged | no face has the name, but a face lists it as an alias, or the name is a piece of a face that is whole again | the name moves to that face (`rename_entity`), noted |
| missing | none of the above | the reference stays in its set. The load or BC is **broken** |

Broken picks:
- They are never dropped. The set keeps the reference.
- `cmd::link::broken()` lists each one: the definitions acting through it (loads, BCs), the face
  and body, and where the face was (its area centroid in mm when last taken, kept in
  `DesignLink.places`).
- `Session::execute` refuses every `solve.*` command while any are broken, and the message names
  each one.
- The strip lists them with **Re-pick** (replace the face with the faces picked in FieldCraft's
  view) and **Remove** (drop the face from the set, or delete the load or BC when the face was all
  it had).

Re-mesh: after an update that kept the model, the meshing commands that made the old mesh
(`ModelApp::mesh_history()`) run again with FieldCraft's own mesher, one background job at a time.

## UI states (the strip above FieldCraft in Simulate)

| State | Shown |
|---|---|
| no link | nothing (FieldCraft as it was) |
| replace? | "FieldCraft has a study open. Replace it with `Body` from `Design`?" **Replace** / **Cancel** |
| linked, current | link icon, "Linked to `Body` in `Design`", *Update automatically*, **Show in Design** |
| changed | as above, plus "Design changed: update geometry" and **Update** |
| updating while busy | "Design changed: updates when meshing or the solve ends" |
| design not open | "`Design` isn't open" **Open design** (path hint) |
| broken | one row per broken pick: what, face, body, where it was; **Re-pick** **Remove** |
| flagged | after an update, a row per split / by-geometry pick: "check this" |

In Design, the browser badges each body row that has a live study (a warning badge once the
design has changed since the study took it). **Show in Design** switches to Design, shows the
design's tab and selects the bodies.

## Extending to CamCraft, then PCBCraft

The SolidCraft half is meant to be shared. Only the receiving end differs between Crafts.

- `craft_link.rs` gathers an `Outgoing` (bodies, names, aliases, `DesignLink`) per Craft. The
  design id, body ids, hash and change detection are the same for all three.
- Each Craft implements the same contract: a `link_inbox` plus a `*.link` command that takes the
  bodies, re-resolves by the §4 table, stores `DesignLink`, reports outcomes and broken picks,
  and refuses its "run" step while picks are broken.
- CamCraft (Manufacture), built (`crates/ui-egui/src/cam_link.rs`): taking a body to
  Manufacture hands CamCraft the body's native record with each face's persistent name and
  `exact` flag, in memory (`SCLINK01`, read by `camcraft_kernel::solidcraft`, the same path as a
  `.sc` design's model cache). CamCraft meshes it with its machining mesher and keeps the names
  beside the facets, so setup and operation face picks carry the SolidCraft name. The link (design
  id, body name and feature, content hash, path hint) is held by the window. On a changed hash the
  strip under Manufacture says **Design changed: update geometry** with **Update**, *Update
  automatically*, and **Show in Design**; the browser badges the linked body. Update re-imports the
  body onto the same model (one undo step, `UpdateModel::with_source_faces`): each pick follows
  its face by name (`camcraft_geometry::source_follow`: exact, by geometry, split, merged), an
  operation with a followed pick is marked for review before posting, and a pick that cannot
  follow stays and is listed in the strip by operation and face name. Generate refuses that
  operation (and Regenerate all), naming the picks, until the pick is made again. With nothing
  broken, the stale toolpaths regenerate after the update. The link is saved with the design,
  beside the CAM project (`manufacture_link` under the Crafts' work, decision 12), so a reopened
  design is linked again. CamCraft's status bar is hidden while it is embedded: what it says shows
  as SolidCraft's status, except a broken pick, which only the strip names.
- PCBCraft (Electronics), built (`crates/ui-egui/src/pcb_link.rs`): two directions.
  **Make Board from Face** (a flat face's menu, or `electronics.execute {command:
  "board_from_face"}`) hands the face's loops, in the face's own plane, to PCBCraft as the Board
  Outline (a new board when none is open; the outline drawings replaced otherwise). The link keeps
  the face by its persistent name; a changed outline shows **Design changed** on the strip under
  Electronics with **Update** and *Update automatically*. **Send Board to Design** builds the
  board back as a body `Board` on the face: a sketch of the outline extruded by the board's
  thickness away from the face. Each placed part comes in as its 3D model
  (`crates/ui-egui/src/pcb_models.rs`): the footprint's own model (KiCad-style
  `${KICAD9_3DMODEL_DIR}/…` path, offset, rotation and scale from the KiCad import), else the
  KiCad package a basic-components footprint fits (`pcbcraft_app::basic_model`). The path is
  looked up in the 3D model library set in Settings › Electronics (kept in
  `crafts/electronics/models.json`), a `.wrl` by the `.step` beside it, and inserted with Insert
  STEP (unlinked, rigid matrix: footprint pose × KiCad's model placement, a bottom part turned
  over, never mirrored). SolidCraft's import cache makes a re-send read nothing again. No library
  ships with SolidCraft: KiCad's `kicad-packages3D` (CC-BY-SA 4.0 with an exception for designs),
  only its `.step` files, is the library to point at. A part with no model, no library, a file
  missing or a scaled model is a box (its fabrication outline, else courtyard, else lands) at
  its package's typical height, the feature named `Part R1 (estimated)`, and Send says which
  and why. Sent again, or after an update once it was sent, the board's sketches and model
  components are deleted and it is rebuilt in place, one undo step each time. A face that is
  gone or no longer flat is named on the strip and blocks Update and Send. Update replaces only
  the outline drawings the face made, so holes drawn on the board stay.
  **Mounts.** The board's round holes (circular Board Outline cutouts, and mounting-hole
  footprints: one non-plated hole, no copper) link with standoffs on the face: **Make
  Standoffs** (strip, or `electronics.execute {command: "mounts", height}`) draws a `Board
  mounts` sketch on the face, a ring per hole (hole + 3.2 mm outside, the hole's diameter
  through) named M1…, extrudes them as `Board standoffs` bodies, and stands the board on them.
  A hole moved on the board, or a ring's centre moved in the design, shows **Mounting holes
  moved on the board** / **Mounts moved in the design** with Update (or updates automatically):
  a design move moves the hole on the board (a footprint's by moving the footprint), then the
  board is sent again. A hole gone from the board, or a ring or the sketch gone from the design,
  is named on the strip and blocks Update and Send until Remake Standoffs. The link, with its
  face drawings, mounts and model components, is saved with the design beside the board
  (`electronics_link`). Not yet: standoffs joined to the enclosure body (they are separate
  bodies so the linked face keeps its outline), and the board as a linked component.
- `DesignLink.app` names the source app, so a link from another app can be added later.

## Decisions

1. **In memory, not an exchange file.** Everything runs in one process on one kernel, so the
   B-rep is handed over as is. RFC 0001's `.craftx` is still for separate apps.
2. **The permanent id is in the design's metadata.** Paths move, and `Session::document_id` lasts
   one session only. The first send writes the id, which is an undo step and makes the design
   dirty. Save As gives the copy a new id (one undo step, saved with the copy), so the copy is a
   design of its own: studies linked to the original stay linked to the original file, and
   the copy links only to what is sent from it. Save keeps the id.
3. **Asking before replacing, not adding.** FieldCraft holds one design per study. Sending
   another body while a non-empty study is open asks to replace it (a programmatic call needs
   `replace: true`). Sending the same linked body again updates it. Multi-body studies come from
   sending a part (component): its bodies go together.
4. **One live study per body.** It's the study open in Simulate. A saved study is linked again
   when it is opened.
5. **"Changed" means the content hash changed, not the revision.** Edits elsewhere in the design
   don't ask for an update.
6. **Updates never run mid-job.** Auto-update waits for `busy()` to clear. A solve already
   running finishes on the old geometry.
7. **Missing picks block solves in the engine, not the UI.** The refusal is in
   `Session::execute`, so scripts, MCP and the journal all meet it. It applies only to studies
   with a link, so standalone FieldCraft is unchanged.
8. **A linked study has no feature graph or defeaturing.** The design stays SolidCraft's.
   `history` is `None` for linked bodies.
9. **The link format is additive.** `geometry.link` is written only for linked studies. FieldCraft
   builds older than this one refuse to open a linked study (`deny_unknown_fields`) rather than
   lose its link.
10. **`geometry.link` isn't in FieldCraft's catalogue.** It needs a host to hand bodies over, so
    it's listed as unlisted. It is still a journalled, undoable command.
11. **No Craft start pages; one way in.** A Craft with nothing open shows SolidCraft's own page
    (`craft_start.rs`). All three offer the design's bodies the same way and take nothing without
    a click, so the page always names the body that goes in, even in a design of one body.
    Manufacture and Simulate take the body; Electronics makes its board from the body's largest
    flat face (and can still start a schematic or an empty PCB). In Design the body, part and
    face menus have one **Send to ▸ Simulate / Manufacture / Electronics** (`craft_send.rs`); on
    a flat face Electronics reads *Electronics (board from this face)*. Command search has *Send
    to Simulate / Manufacture / Electronics*; scripts and agents call `craft.send_to {to, body?,
    component?, face?}`. The older ids stay as aliases: `craft.simulate`, `manufacture.execute
    {command: "link"}`, `electronics.execute {command: "board_from_face"}`, `ui.boardFromFace`.
    Manufacture takes one body per send, so a part of several bodies asks which. It can
    machine several bodies of one design, each linked: sending a body while it machines others
    is an explicit choice, asked on Manufacture's strip (`join` for scripts, refused without
    it): **Replace** takes the others out of CamCraft's job with the operations that machine
    them, **Add as another model** machines it beside them, **Add in a new setup** gives it a
    setup of its own with fitted stock. Bodies linked from another design are always taken out
    (only Replace is offered), so the job never keeps models of a design that is not shown.
12. **The Crafts' work is kept in the design's file.** On Save, the work the design owns
    (CamCraft's project text, FieldCraft's study and PCBCraft's packed project, the binary ones
    in base64) goes into the design property `org.solidcraft.blueprint.crafts`, written without
    an undo step (`craft_keep.rs`). The work belongs to the tab it was made or opened in, so its
    unsaved changes make that design unsaved: Close and Quit ask about it, naming each Craft's
    work. Opening the design again opens its work in the Crafts the first time a Craft's
    workspace is shown, unless they hold unsaved work of another design.
13. **The Crafts' settings are SolidCraft's.** Settings has a Workspaces group with a page per
    Craft, drawn with SolidCraft's settings kit, and each Craft keeps its settings in
    `crafts/<workspace>` in SolidCraft's settings folder, never in its own app's.
14. **Stale work is shown wherever the design is.** Each link is compared with the design once per
    design revision whichever workspace is shown (`craft_stale.rs`), not only while its Craft is
    on screen. Out-of-date work has an **Out of date** badge on its row of the workspace menu, a
    warning on its row under the design in the browser, and, in Design, a small notice over the
    view ("Simulate is out of date", "Simulate, Manufacture are out of date") with **Update all**.
    The badge is in the warning colour. The notice has a close: closed, it stays away until a
    workspace goes stale that was not stale when it was closed (or the same one again after an
    update), and it waits while the usage statistics notice is up, so a first run shows one at
    a time. A reopened design knows its study is stale before Simulate opens it: the study's
    link (design id, bodies, hash) is kept beside it (`simulate_link`) and compared with the
    design once per revision; Update all on such a study lets it take the design when Simulate
    opens it, as a reopened study does by itself.
15. **Update automatically, by cost and by who it changes.** Manufacture's update takes about
    0.03 s and changes only CamCraft's own work, so *Update automatically* is on by default: its
    toolpaths follow the design in the background. Electronics' outline update is as cheap and is
    on by default too, until the board has been sent back to Design: from then on an update
    rebuilds the board in the design, an undo step the user did not make, so it waits for Update
    unless the user turns *Update automatically* on. Simulate stays manual (FieldCraft's setting,
    off by default): an update remeshes and the results need a new solve. Its staleness is made
    obvious instead (badge, browser warning, Design's notice); Update all from Design hands the
    geometry over at once and the remeshing runs when Simulate is next shown.
16. **Simulate's results are kept with the design when they are small.** Saving keeps the study
    with its solved results when they add at most 1 MiB (`RESULTS_KEPT`); a reopened design then
    shows them without solving. Larger results are left out and the study is solved again when
    Simulate first shows it (`simulate_resolve` under the Crafts' work), so files stay small: the
    end-to-end part's 7,456-element study has 2.9 MB of results, which would take its `.sc` from
    0.34 MB to 1.85 MB, and shows the same result again about 1 s after Simulate opens (mesh and
    solve).
17. **A first-visit tour.** Each linked workspace shows a four-step tour the first time it is
    shown, in SolidCraft's toast (`craft_tour.rs`): what it does, Send to, the link strip and
    Update. Skip Tour or the × ends it; Help ▸ Workspace Tour shows it again. The tours seen are
    kept in SolidCraft's settings folder (`crafts/tours.json`). It shows at the bottom centre of
    the view, above the navigation bar, clear of the Crafts' side panels; when a Craft's dialog,
    toast or notice is there it moves to the top centre, or a bottom corner, clear of it and of
    the view's centre.
18. **A renamed face is said only when it was renamed.** After an update, FieldCraft reports a
    meshed face as renamed only when most of its mesh still lies on the design and mostly on a
    face of another name (`names.rs`, `rename_stale`); a face that moved (a longer body) lies on
    no face any more and is left to the remesh. The warning names the face, the name it lies on
    now and the body to remesh.
