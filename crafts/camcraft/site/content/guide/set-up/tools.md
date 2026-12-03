+++
title = "Tools and tool libraries"
description = "Create tools, set holders and tool numbers, and exchange CamCraft tool libraries."
weight = 3
aliases = ["guide/tools/"]
+++

## Create and edit a tool

Open {{ <icon name="tools" /> }} **Tools** in the Setup ribbon group. Choose **New tool…**, give the
tool a unique name, and select its type. Enter its cutter, flute, shank,
holder, speed and feed values. Choose **Add tool** to save it.

**Tools** opens the separate **Tool library** window, not a dock pane.
You can keep it open beside the viewport while Properties shows another
subject. The old Tool library dock tab is gone. **View > Tool library…**
also opens the window. On **Cutting tools**, choose **Document** for the
job's tools or **Catalog** for built-in tools. Tool type and name filters
apply to both sources. **My library** shows your own tool components (see
[Tool components and stacks](#tool-components-and-stacks)).

The window has one header and one footer on each page. The header has the
way back, the name of the page, and the **Cutting tools** and **Holders**
tabs. The footer shows a hint and the page buttons: **Close** on a list,
or **Duplicate**, **Cancel** and **Apply** on an editor.

The tool list has one header row with one search box, **Search tools**.
The search reads the name, type, diameter, holder, tool number, part
number and vendor. The header shows "N of M tools". The rail on the left
shows each tool category. The list has a **Recipes** column and an
**in document** column.

To change a document tool in this window, choose **Edit** in the Document
list. The list becomes a rail of tools; **All tools** returns to the list.
The **Tool** tab edits the type and geometry. The **Details** tab edits
the material group, catalog facts and tool number. Change the fields and
choose **Apply**. A geometry and catalog edit is one undo step. The window
keeps its own draft; typing there does not overwrite a separate Properties
draft. Selecting a tool in the window does not retarget Properties.

The **Tool** tab shows the name, the tool number, the flutes, the helix
angle, the tool material and centre cutting. It also shows the stick-out
and the gauge length that comes from it. A clamping range check tells you
when the shank is outside the clamping range of the holder. The default
view is a side drawing of the tool to scale.

When you add a tool on a machine with reserved pockets, the window shows
the same next tool number that **Add tool** gives. A machine whose probe
pockets are all in use gets a refusal that says what to do. If the
tool's speed is outside the spindle range of the mounted machine, the
window and the MCP `add_tool` tool warn at once. The machine check names
the fix: edit the tool's speed, or apply cutting data.

You can still select a document tool in the browser to edit its settings
in Properties. **Edit tool shape** opens the existing shape window; if
Properties shows another tool, it first moves to this tool for shape editing.
Edits and imports enter the undo history. A geometry change can make the
operations that use the tool stale. Generate those operations again before
posting.

The **Catalog** source in the Tool library window offers built-in tools. Choose
**Add** beside an available entry to copy it into the document. The copy
can then be edited. On the **Details** tab, **Tool information** stores
part number, vendor, coating, helix angle and notes. These facts travel with
the tool in a project and in a library. Import matches tools by name, not
by part number.

A tap stores its hand. The tap editor has a **Left-hand tap (posting
unavailable)** checkbox; older tools are right-hand. No built-in post
writes a left-hand tapping cycle, so CamCraft refuses a left-hand tap at
posting, before any NC file is written. The message names the operation and
the tool: `<operation>: left-hand tap <tool> is not supported by posting`.
Right-hand output is unchanged. The hand travels with the tool in
projects, tool libraries and undo.

A cutter also stores its hand. Each tool kind that turns a spindle has a
**Left-hand cutter (spindle reverse, M4)** row. A left-hand cutter posts
`M4`. A post that cannot reverse the spindle refuses a left-hand cutter by
name, at creation and at posting. A change of the hand makes the
operations that use the tool stale. A project with a left-hand cutter
needs project file version 83 or later.

Choose **Edit tool shape** to open `Tool shape: <name>`. The holder
library comes first, followed by the **Body** and **Profile** tabs. Body
imports and drawn profiles are edited there; Properties keeps the tool's
settings. **Close** closes the shape window and keeps the tool.

The side preview draws the holder bands used by the collision check.
For a machine-default holder you have not changed, it includes the
conservative parameter-cylinder floor that the checks use. The 3D body
view appears while a Pick button is armed for a tip or axis pick.

A **Waterjet nozzle** is a tool kind for waterjet machines (see
[Machine types](@/guide/check-and-post/machines.md)).

**T-slot, keyseat and dovetail cutters** cut an undercut, with a
[Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut)
operation. The diameter is the head's, the flute length is the head's
height, and the shank diameter and length are the neck's. A dovetail also
has a **Flank angle**, the angle between its bottom face and its flank, and
a **Corner radius**, the radius of its tip corner. The head is widest at
that corner's equator, one corner radius above the tip; a corner radius of
0 is a sharp corner. The undercut geometry, the gouge checks and the stock
simulation read the corner radius, and the tool editor shows it.

A **Lollipop cutter** has a ball head on a narrower neck. The diameter is
the ball's. The flute length states where the neck leaves the ball, not the
ball's height: the ball continues to one diameter above the tip. A 10 mm
ball with a 4 mm neck accepts a flute length from 5 mm to about 9.583 mm; a
flute length of 10 mm is refused. The shank diameter and length are the
neck's, and the stated cutter must contain the whole ball. The gouge checks
and the stock simulation judge the whole ball.

**Centre cutting (may plunge into solid)** states whether the cutter can
plunge into material. Set it from the real tool's specification. Turning
tools also have orientation or touched-off corner settings. These describe
the point touched off on the machine; see [Turning](@/guide/operations/operations-turning.md).

## Cutting data for wood and plastics

On an operation's **Feeds** tab, open **Cutting data** and select
**Workpiece material**. The choices include **Softwood**, **Hardwood**,
**MDF**, **Plywood**, **Acrylic (PMMA)** and **HDPE**. The list also has
the metal **Copper (C11000)**, with its own cutting data rows. State the tool's
**Tool material** and **Flutes** too. The suggestion shows cutting speed,
chip load, spindle rpm and feed. **Apply suggestion** writes the spindle
and feed as one undoable change; first apply or revert any other edits
on the operation page.

For example, for a plywood pocket with a carbide end mill, select
Plywood, Carbide and the cutter's actual flute count. Read the suggested
rpm and feed and any machine-limit notes before applying. The router
material tables use the cutter diameter to choose chip load. A spindle
limit changes the suggested rpm and recomputes feed at that rpm to keep
the chip load; the readout says when it does so. These are starting
suggestions: check them against the cutter and machine specifications.

A missing material, tool material or flute count produces **No
suggestion** with the reason. Supply the named input; CamCraft does not
guess it. The tool editor's **Cutting data** group also has **Add material
row** for storing your own rpm and feed for each material. **Apply** saves
those rows. A repeated material or a non-positive rpm or feed is refused
by the tool's name. Rows and the material choice travel with the project.

## Recipes tab

In the Tool library window, the **Recipes** tab of a tool holds one
recipe for each work material. A recipe is the tool's spindle speed and
feed for that material. The tab explains this at the top. The row of the
stock material has a star. Each row also shows the surface speed and the
chip load that come from its speed and feed.

- **Add material…** adds a row for a material that the tool has no row for.
- **Suggest feeds and speeds** fills a row from the cutting data tables.
- **Copy recipes from tool…** copies the rows of a different tool.

Choose **Apply** to keep the rows. Check each suggested value against the
cutter and machine specifications.

## Holders and profiles

A milling tool without a custom body uses the holder cylinder stated by its
diameter and length. The editor's **Profile** tab offers **Draw holder**
and **Draw cutter**. A custom holder profile is a table of axial positions,
radii and optional arc radii. Choose **Apply profile** to store it.
**Draw cutter** edits the cutter, neck and shank outline; choose
**Apply cutter** to store that outline.

The **Holder library** below the holder profile offers built-in BT30,
BT40, CAT40, Tormach TTS and straight-shank holders. Select **Library
holder**, set the gauge length and projection, and choose **Apply holder**.
Gauge length runs from the spindle gauge line to the holder nose.
Projection runs from the tool tip to the holder nose. The picker checks
that the tool shank fits the selected clamp. The tool stores the applied
holder by its library name, and the Properties show the holder diameter
and length of that entry. The profile table shows its outline. If you
edit a point and choose **Apply profile**, the holder becomes a custom
profile.

The library holder is a reference: its entry name, gauge length and
projection travel with the tool. A corrected library entry therefore
reaches tools that name it. An unknown entry or an invalid fit is refused
by name; CamCraft does not substitute another holder. Applying an
unchanged outline keeps the reference. Editing a point makes it custom.

**Breaking file change:** holder references require project format
version 70 or later, and `.camtools` version 4 or later. Older builds
that support only project version 69 or tool-library version 3 refuse
these newer files. An older drawn copy loads as a custom profile with
the same outline. An older holder cylinder keeps its own dimensions;
neither is silently converted into a library reference.

The holder library now has more tapers and holders:

- HSK-A63, HSK-F63, HSK-E40, HSK-E32, SK30, SK40 and router ISO30 holders,
  each with ER collet chucks and Weldon side-lock holders.
- BT50 and CAT50 holders with ER and Weldon noses.
- SK50 holders (ER16 to ER50, Weldon), and ER50 collet chucks on the
  BT40, CAT40, SK40, BT50, CAT50 and SK50 tapers.
- DIN 69882-8 shrink-fit chucks on each taper except TTS. The picker
  groups them as one "<taper> Shrink" entry.
- Built-in ER collets from ER11 to ER40. A built-in ER chuck, a collet
  and a built-in solid tool make a tool stack.

The **Holders** tab of the Tool library window opens the **Holders**
page. Its search box, **Search taper, clamp, size or name**, reads the
taper, the clamp, a size and the name. Click a holder to see its facts and
the tools that use it. A built-in holder cannot be edited. Choose **Copy
as user holder** to make a holder that you can edit. A user holder opens
in a form: taper, clamp, clamping range, gauge length and diameters. A
drawing shows the spindle nose and the shank range. **Apply** updates
each tool that uses the holder in one undo step. CamCraft refuses an edit
that breaks the fit of a tool, and names the tool.

Check the dimensions against the real assembly. A library entry does not
measure the holder installed on your machine.

## Imported and modular tool bodies

Add the tool before importing a body. On **Body**, choose **Import body…**
and select a STEP, STL or OBJ holder or assembly model. For a spindle tool,
set **Tool axis (model direction, tip to spindle)** and **Tip offset
(model origin above the tip)**. **Pick tip** and **Pick axis** can place
these from the preview. Choose **Apply body** to save the placement.
Orbit, zoom and picks change the preview until applied.

A turning holder uses radial and spindle directions and a tip point in the
turning frame. A boring bar can choose its body frame. Check the preview
and any insert-zone settings before applying the body.

An imported body can contain multiple modular pieces. The **Assembly**
section lists each piece and its named coordinate systems. Choose
**Attach piece…** to add a STEP, STL or OBJ adapter or clamping unit.
Blank **Target CSYS** and **Piece CSYS** fields request an automatic mate
between a unique ISO 13399 `MCS` and `CSW` pair. To resolve an ambiguous
mate, choose **Target piece** and enter the two coordinate-system names.
The piece list uses indexes starting at zero. **Remove** removes one piece
as an undoable change; it cannot remove the last piece.

STL and OBJ do not carry named STEP coordinate systems. If automatic
assembly has no suitable frames, use suitable named STEP models or the
explicit placement options exposed through [MCP](@/guide/automate/mcp.md).
CamCraft refuses missing or ambiguous mates instead of guessing.
The combined body is saved with the project and tool library.

**Clear body** removes an applied body. A milling tool then returns to its
holder cylinder. A turning tool without a body does not have a judged
holder. Read the operation's warnings and [refusals](@/guide/reference/refusals.md).

## Tool components and stacks

A tool can be built from components: for example a holder, a collet and
a cutter body, or a lathe holder and an insert. The list of components
that builds a tool is its component stack. The document holds a table of
shared components. An edit of one component updates each tool that uses
it in one undo step, and the operations of those tools go Stale.
CamCraft refuses by name the delete of a component that a tool uses, and
a stack whose parts do not fit.

CamCraft reads ISO 1832 insert codes and ISO 5608 holder codes. It checks
that an insert fits the seat of a holder and that a shank fits a
coupling. Each mismatch has a named reason.

In the Tool library window:

- The **Tool** tab shows the **Component stack** of the tool. **Apply
  stack** applies it as one undo step. **Detach to standalone tool** keeps
  the tool without its links to the components.
- The stack shows the gauge length, the cutting diameter and the corner
  radius of the whole stack. **Swap** puts a part that fits in the place
  of one part, in one undo step.
- The **My library** source shows your component library and the
  document's component table. **Show compatible parts** shows only the
  parts that fit the selected part.
- The component editor edits the name, the insert code and the holder
  gauge length. Its **Apply** updates each tool that is built from the
  part, in one undo step.

Multi-seat indexable face mills and end mills take their whole tool record
from the document's components: flutes, flute length, centre cutting,
tool material and cutting rows. One edit of the shared insert updates
each such tool.

A turning tool can be built from a lathe holder or boring bar and an
insert. The **Component stack** offers the lathe holders and the inserts
that fit them. It shows the nose radius, the orientation and the
inscribed circle. The stack gives the nose-centre tip, the orientation
(1 to 8), the nose radius and one clearance body for the whole stack. An
edit of the insert updates each tool that uses it.

The project saves its component table and the component stack of each
tool (project file version 84). Your own components are in the user
component library, `components.camcomponents`, next to the built-in
holders and starter tools. **Save to My library** adds a component to it.
A change in the library goes into a project only when you choose **Sync
from library**, which is one undo step. Opening a project never applies a
library change by itself.

Agents use the same commands through `list_tool_components` and the other
tools of [MCP](@/guide/automate/mcp.md).

## Plasma torch recipes

A plasma torch can carry cutting-data recipes for a material and an exact
plate thickness. A recipe stores cut feed, kerf and optional pierce and
height data. Projects, tool libraries and MCP tool definitions preserve
these rows. The tool page preserves them but does not show them as plain
material rows or offer a recipe editor yet.

The stored recipe does not change the operation or posted program yet.
See [Stored torch recipes](@/guide/operations/operations-plasma.md#stored-torch-recipes)
for the fields, validation and current limits.

## Import and export

**Export library…** writes all document tools to a `.camtools` file, a
Tormach PathPilot `.csv` tool table, or a Hurco WinMax `.TCM` library
(selected by the save filter or extension).
If the chosen filename has no extension, CamCraft adds `.camtools`.
The native format is JSON with `format: "camcraft-tools"`, a `version`,
`units: "mm"` and a `tools` array of `{name, definition}` records.
The writer selects the version required by the stored tool data; a
library with holder references requires at least version 4. A library
with a left-hand cutter requires version 7. Version 8 carries tool
components and tool stacks. The import adds the tool components in the
same undo step and reuses a component with the same content. It refuses
a different component with the same id.
Lengths in `.camtools` remain millimetres even when the display uses
inches. Controller tool numbers belong to the document and are not stored
in `.camtools` definitions.

**Import library…** accepts `.camtools` or `.json` files in this native
format, Tormach PathPilot `.csv` mill tool tables, and Hurco WinMax
`.TCM` tool libraries. It also accepts a bare JSON array of `{name,
definition}` records, such as the tools listed by MCP `get_job`. A
`.json` extension alone does not make a vendor library compatible. Fusion
and HSMWorks library formats are not supported.

Choose the import mode before opening the file:

| Mode | Effect |
| --- | --- |
| **Add (rename duplicates)** | Keep existing tools. Skip an identical tool. Rename a different tool with a used name to `Name (2)`, then the next free suffix. |
| **Update same-named** | Update tools with matching names in place. Keep their controller numbers and operation references. Add new names. |
| **Replace library** | Update matching names and add new names. Remove document tools absent from the file, unless an operation uses one. |

**Import tool holders** (in **Settings > Tools and import**; the
**Import…** menu has a link to it) controls whether imported bodies accompany the
tools. It is checked by default and remembered as a user preference.
In Add mode, clearing it adds bare tool records. In Update or Replace
mode, clearing it keeps an existing document holder; a file with no body
also keeps that holder. The retained holder must fit the incoming tool.
An imported body change can make operations stale.

The whole file and the planned import are checked before any change.
An import is one undo step. The result states which tools were added,
renamed, skipped, updated, replaced or removed, and which holders arrived.
See [CLI](@/guide/automate/cli.md) and [MCP](@/guide/automate/mcp.md) for headless exchange.

## Machine tool tables (Tormach PathPilot and Hurco WinMax)

CamCraft imports and exports controller tool tables so the tool numbers
and diameters in your job match your machine or simulator without re-typing
every row.

### Tormach PathPilot (.csv)

**Bring tools from PathPilot into CamCraft:**

1. On the PathPilot controller (or PathPilot Hub), open the **Offsets** tab
   and choose **Export**.
2. Type a filename and save the `.csv` file. On a machine, copy the file to
   a USB drive from the **File** tab.
3. In CamCraft, match the document units (**mm** or **Inches**) to your
   PathPilot machine units (or pass `"units"` in MCP/script calls).
4. Open **Tool library**, choose an import mode (use **Replace library** if
   replacing an existing tool set that shares `T` numbers), and choose
   **Import library…** to pick the `.csv` file.

CamCraft reads each populated row's tool number (1–1000), diameter,
description, and optional tokens (`R:` corner radius, `loc:` flute length,
`<n>FL` flute count, material, and Tormach `[part]` number). It keeps the
PathPilot `Description` as the tool name and skips empty tool slots.
PathPilot `Z offset` values are machine placeholders and are not treated
as tool stick-out; negative `Max RPM` values (such as `-2.0` on a probe)
are markers, not spindle speeds. Complete missing fields such as flutes,
flute length, speeds/feeds, and holder geometry in CamCraft before
generating toolpaths.

**Send CamCraft tools to PathPilot Hub or the machine:**

1. Assign each tool the controller number you want to post (`1`–`1000`).
   When posting, CamCraft writes those controller tool numbers as `T<n>`
   (and `H<n>` length offsets).
2. In **Tool library**, choose **Export library…** and save with a `.csv`
   extension (using the document units that match your PathPilot machine
   or Hub profile). CamCraft writes the required `Mill Tool Table` header
   row and `Tool number,Description,Z offset,Diameter,...` columns with
   zeroed offsets.
3. In PathPilot or PathPilot Hub, open the **Offsets** tab, choose
   **Import**, and select the exported `.csv` file so the simulator or
   machine holds the same tool numbers and diameters as your posted `.nc`
   program. Touch off or enter tool Z offsets on the controller before
   cutting.

### Hurco WinMax (.TCM)

**Import library…** also reads Hurco WinMax `.TCM` XML tool libraries,
preserving tool numbers, names, diameters, flute counts, flute/tool
lengths, angles, tip radii, thread pitches, manufacturer names, and
`AbsoluteGaugeLength` (as the holder gauge length). Hurco `ToolType` codes
are mapped strictly to CamCraft tool kinds; any WinMax tool type that
CamCraft has no matching kind for (such as keyseat, dovetail, corner
round, or back spotface cutters) is refused by name rather than guessed.

**Export library…** with a `.TCM` extension writes UTF-8 XML with a BOM
and CRLF line endings containing only the tool geometry fields CamCraft
owns. Control state (`UsedTime`, `Flags`, `GeometryFlags`, and probe
offset indexes) is omitted so importing into WinMax does not reset tool
life or probe data. Acceptance of exported partial `.TCM` files on a
WinMax 9.01 control still requires verification on the machine.

## Tool numbering

**Tool number** sets the machine's controller number.
Zero means the tool's position in the document tool list, starting at one.
An explicit number must be between 1 and 99999. A post can impose a smaller
controller limit. The tool number supplies the posted `T` word and the
length-offset number where that post uses one. Tools imported from a
PathPilot `.csv` or Hurco `.TCM` table keep their file's controller
numbers (`T<n>`), and importing is one undoable step.

Two different tools cannot use the same explicit number. A later post
check also detects a clash between an explicit number and an automatic
list-position number. The check applies to the tools used on each machine,
including tools used by different setups on that machine. Assign distinct
numbers that match the real machine's tool table before posting.

## Common refusals

| Message or condition | Action |
| --- | --- |
| `the document has no tools to export` | Add a tool before exporting. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, unsupported version or unsupported units | Use a valid `.camtools`, PathPilot `.csv`, or Hurco `.TCM` file. Keep PathPilot row 1 intact. |
| A tool appears twice, has no name, or has invalid sizes | Correct the named record. Sizes must be finite and valid for the tool type. |
| Hurco tool type has no CamCraft tool kind | Remove or convert the named unsupported Hurco tool type (for example keyseat, dovetail, or back spotface). |
| `tool number T<n> is already '<other>'s` | Use **Replace library** mode or renumber the conflicting document tool first. |
| `nothing to import` | Every imported tool already matches the document. No change is needed. |
| `replace would remove tool` | Keep that tool in the library or assign another tool to the named operation. |
| A retained or imported body does not fit | Correct the tool and body dimensions or placement. The import applies nothing. |
| A mate is absent or ambiguous | Supply the required frames and select the named target and piece coordinate systems. |
| `<operation>: left-hand tap <tool> is not supported by posting` | Use a right-hand tap, or thread another way. No post writes a left-hand cycle. |
| `would both post as T` | Give the two named tools distinct controller numbers. |

These checks do not replace measurement, a correct machine tool table or
[proving out the program](@/guide/fundamentals/proving-out.md).
