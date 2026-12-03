## #5184 - 3D Pocket keeps to its picked faces

**Decided.** A 3D Pocket whose source is a selection of faces clears only
the footprint of those faces. The picks resolve to facets with the
existing `finish_picks` code (the 3D Finish, #4734). The footprint is the
XY projection of the picked facets. It is intersected with the machining
region (the model's silhouette, after the area controls). A 3D Pocket on
the whole entity, or with no picks, clears the whole model as before.

A selection that cannot limit the clearing is REFUSED by name: no face
(only chains or points), faces seen edge-on along the tool axis (a wall),
picks on several models, or a footprint outside the machining area. The
3D Finish keeps its note and whole-model path. The 3D Pocket does not,
because a pocket that clears more than the user picked removes material
that the user did not choose.

**Why.** `selection_drives_region` leaves `Pocket3D` out on purpose: the
level law sections the facets at every plane, so a picked loop cannot
author the islands. Intersecting the footprint with the region leaves
the islands alone and only limits where the rings may reach. That is a
small change, and it uses a law that already exists. A new algorithm is
not needed.

**Dropped.** (a) Refuse every pick on a 3D Pocket and set `area_applies`
false: the pick tool and the Include boundary then lose a use that
works. (b) A note only, as for the 3D Finish: the output would still
cut more than the pick. (c) Add `Pocket3D` to `selection_drives_region`:
the 2D selection walk would then replace the silhouette with loops of
the picked faces, and a pocket floor would lose its islands.

**Reading.** An Include boundary cannot extend the cut past the picked
faces: the picks limit, the boundary refines inside. The viewport region
preview of a 3D Pocket still shows the model's silhouette (not changed).

**Cost to change.** `finish_picks::keep_region` and the one call in the
`Pocket3D` arm of `generate.rs`.
