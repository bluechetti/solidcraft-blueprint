+++
title = "Command line"
description = "Process projects and scripts without a window, or send MCP calls to a running window."
weight = 1
aliases = ["guide/cli/"]
+++

`camcraft-cli` normally runs headless: the same commands and the same post
gate as the window, with no UI. With `--ui`, it controls an existing window
instead. Build it as shown in [Install](@/guide/getting-started/install.md)
(a debug build is `target/debug/camcraft-cli`; a release build is
`target/release/camcraft-cli`). The headless output examples below were run against the
0.18.0 build from this repository, from the repository root, and the output
is trimmed where noted. Log lines (timestamps) are shortened to their
message.

## Open a file in the window

Use the desktop executable `camcraft-ui` to open one file from the
command line. This starts a new window; it is separate from the `--ui`
connection to an existing window described below.

```sh
camcraft-ui part.step
camcraft-ui job.camproj
camcraft-ui --mcp-port 7915 part.stl
```

The window accepts `.stl`, `.obj`, `.step`, `.stp`, native `.sc`
Solidcraft designs, and `.camproj` projects. A model goes through the
normal import command; a project goes through the normal open command.
An option's value is not treated as a file path.

More than one file, an unknown extension or a path that is not a file is
refused by name on the status line (`open refused: ...`). The window
still starts with an empty project. This does not forward files to an
already running window. On macOS, passing the path to the binary works;
`open -a` file events are not supported by this startup argument path.

`camcraft-ui --read-only job.camproj` opens the project read-only. Use it
for a shipped example, a released job or a reference copy on a shared
folder. You can make changes. Save does not write over the opened file:
it opens Save As. Choose a different path to write your own copy and
continue editing it. Choosing the opened file in Save As is refused.
The title bar says **(read-only)** until you save to a different file.
A model file is imported as usual, because an import makes a new
project. An agent gets the same result with the MCP tool `open_project` and `read_only: true`.

## Control a running window

Start CamCraft first. The `--ui` lane sends the same
[MCP tools](@/guide/automate/mcp.md) to that window. Each call runs on the
window's own document and undo history: changes appear there, and **Ctrl+Z**
undoes them. It never falls back to a separate headless document.

Use these command forms (not captured output):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` lists process IDs, versions and open project paths from discovery
files. A crashed window can leave a stale file. With several windows,
choose one with `--window` and its process ID or open project path.
`call` takes an MCP tool name and an optional JSON object. It prints the
tool's answer. `mcp` bridges an agent's stdio MCP session to the window;
it does not start another document. `script` and `process` do not take `--ui`.

- No running window (or only stale or unproved link files): exit 3, with nothing run.
- Several windows without a selection, or invalid arguments: exit 2.
- A refused tool call: exit 1.
- A window busy with another command: exit 4. The link serves one client at a
  time. While an active command (such as a long `generate`) or an open
  `--ui mcp` session holds the link, a second `call` or `mcp` connection waits
  up to 5 seconds for the handshake, prints
  `is busy with another call (nothing ran)` with the window's process ID and
  project (or `an unsaved document`), and exits 4. Wait for the active call to
  finish and retry instead of restarting the window or deleting link files.
- A successful call: exit 0.

Discovery uses the current user's local link folder. Do not share its
files: they contain the connection token. `CAMCRAFT_UI_LINK_DIR` overrides
that folder. A window started with `CAMCRAFT_UI_LINK=off` has no link.

## Help and version

Use `camcraft-cli help` for the command list, or add `--help` to a command
to read its flags without running it. `camcraft-cli --ui --help` describes
the live-window lane. The older headless capture below shows the 0.18.0
usage screen, not the complete current command list.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.camproj> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Generate and post a project

`process` loads a `.camproj`, generates its toolpaths, runs the same checks
as Post, and, with `-o`, writes the NC program.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Without `-o` it only generates and verifies, writing nothing (exit 0 here
too).

Pick the post with `--cps`: a built-in name (case-sensitive, as listed in
the error below) or the path of a `.cps` file.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

## Run a script

`script` runs a JavaScript job through the `cam` verbs (typed in
`assets/scripts/cam.d.ts`; a runnable shape is `assets/scripts/example-batch.js`).
Every world change goes through the same undoable commands as the window.
`cam.log` writes to the log, and the script's last verb answer is printed as
JSON on stdout.

Import a model and a tool library (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` prints each argument on its own line.) `importTools` takes the
mode `"add"`, `"update"` or `"replace"`, optional `holders`, optional
`format` (`"auto"`, `"camtools"`, `"pathpilot"` or `"hurco"`), and
optional `units` (`"mm"` or `"inch"`). `exportTools` also takes optional
`format` and `units` (or detects PathPilot `.csv` and Hurco `.TCM` from
the path extension).
Read [Tools and tool libraries](@/guide/set-up/tools.md) before replacing a
library. That page explains the supported formats, tool numbers and
import refusals. Export a copy before a replacement when you need to
keep the current library.

Generate and post a project (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` with no path saves over the file that `cam.load` opened. It
refuses, and names the file, when that file on disk changed after the load
or the last save. For example, a second CamCraft window, a `git pull` or a
colleague in a shared folder wrote it. Save to a different path, or replace
the file with `cam.save(null, { overwrite: true })`.

## Exit codes

| Code | Meaning | Observed |
|---|---|---|
| 0 | stood: the run finished and, for `process`, verify passed | all runs above |
| 1 | refused or failed: a refused post, a missing file, an unknown post name, a script error | below |
| 2 | usage: no or unknown command, a missing argument, an unreadable script file, or `--ui` with several windows and no `--window` | below |
| 3 | `--ui` only: no running window answered (or link files are stale or unproved); nothing ran | live-window lane |
| 4 | `--ui` only: the window is busy with another call; nothing ran | live-window lane |

Refusals print on stderr, and a refused post writes no file.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.camproj
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

In a shell script, test the code, not the text: `camcraft-cli process job.camproj -o out.nc || exit 1`.

## Agent server

`camcraft-cli mcp` starts a Model Context Protocol server on stdio for an AI
agent; `--connect <host:port>` bridges to a running window started with
`--mcp-port`. It is not covered by the examples above.
