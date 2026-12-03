## #3640 - load and pose a URDF machine model in machine_model

**What was decided**

- A part frame is now 6-DOF: its parent's frame, then its `offset`, then
  a fixed-axis X-Y-Z `rpy` turn (`Rz(yaw) * Ry(pitch) * Rx(roll)`, in
  degrees), then its own joint. `PartSpec` has a new `rpy` field, and
  `PartSpec::new` keeps it at zero, so each generated model is unchanged.
- The URDF XML is read by the small XML 1.0 reader of `camcraft-tools`.
  It is now public as `camcraft_tools::xml`. It now keeps attributes,
  refuses an attribute stated two times, and refuses a `<!DOCTYPE` or
  `<!ENTITY` declaration by name. The nesting limit stays 32. There is no
  new crate edge: `camcraft-sim` already depends on `camcraft-tools`.
- `urdf::read_urdf` gives the file as plain data in SI units
  (`UrdfDoc`). `urdf::load` converts it: lengths times 1000 (origins,
  primitive sizes, prismatic limits, mesh vertices after `<mesh scale>`)
  and angles from radians to degrees.
- `UrdfLoadSpec` has one `UrdfAxis` for each driven axis of the machine
  file. Its `joint` is an `Option`, so "a driven axis with no joint" can
  be stated in plain data and refused by letter. A letter in the map that
  the machine file does not drive is the caller's refusal (#3638).
- A URDF model poses by axis letter, in any case. The joint value is
  `zero + sign * v`. A generated model still poses by part id.
- Each URDF body is `BodyKind::Link` and `BodySource::Urdf`.
  `judged_on()` gives "judged on a URDF machine model". The bodies are
  kept in their link frame; `pose` places them.
- Each mesh body must pass the closed 2-manifold check of
  `FixtureMesh::build`. This includes a `<visual>` mesh that is used when
  a link has no `<collision>`, because it becomes a collision body.
- A binary STL that states more than `MAX_MESH_TRIS` facets in its
  header refuses before any facet is read.
- A mesh path refuses each URI (`scheme://` or `scheme:`) and each
  absolute path (`/`, `\`, a drive letter) on each system. `..` is
  allowed, as in #3638.
- A `revolute` or `prismatic` joint with no `<limit>` refuses. The URDF
  specification requires the element. An unstated `lower` or `upper` is
  zero, as the specification says.
- `MachineModel::mechanical_limits` gives the URDF stop of each driven
  joint (none for `continuous`). `MachineModel::limit_findings` names each
  joint past its stop. Nothing is clamped.
- A URDF `<limit>` that disagrees with the machine-file travel by more
  than `LIMIT_TOLERANCE` (0.001 mm or degree) is a named note. A rotary
  travel is compared as joint values. A linear travel is compared by its
  span only, because the machine-file travel does not know the work offset
  (#2593).
- `tool_link` and `table_link` give `MachineModel::tool_part` and
  `table_part`. A name that is not a link refuses.
- A URDF file over 16 MiB (`MAX_URDF_BYTES`) refuses.
- `generate` and its helpers moved to `machine_model/generate.rs` to keep
  `mod.rs` under 400 lines.

**Why**

Research #2593 designed this file contract. A wrong joint map, a lost
link or a guessed mesh moves the wrong steel in a collision check, so
each of these is a named refusal and never a silent default. One XML
reader keeps one set of safety rules (depth, no DTD, no entities).

**Considered and dropped**

- A second XML reader in `camcraft-sim`, as the issue text proposes. The
  two readers would drift. The tools reader needed only attributes and the
  two named refusals.
- Clamping a pose to the URDF stop. The research says report, never clamp.
- A note when the machine file states no rotary travel but the URDF joint
  has a `<limit>`. The research asks for a note only when both are stated.
- A check of only the `<collision>` meshes for a closed surface. A
  `<visual>` fallback is used as a collision body, so it must be closed too.
- GLB, glTF and COLLADA readers. These formats refuse with the list of
  supported formats.
- The `effort` and `velocity` of `<limit>`. A machine model does not use
  them.

**Cost to change later**

Small. The loader is one module (`machine_model/urdf/`) with one entry
point. The types are plain data with one producer. A new joint type or
mesh format is one match arm and one test.
