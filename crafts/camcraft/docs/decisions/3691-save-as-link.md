## #3691 - Save into another folder keeps relative model links on their files

**What was decided:** the first of the two behaviours the issue offers. The
stored path changes so that the link still reaches the same file.

- Before a save to a project file in another folder, the new command
  `RebaseModelLinks` writes each relative link again, relative to the new
  folder (`parts/x.stl` saved from `old/` into `new/` becomes
  `../old/parts/x.stl`). The parts are joined with `/`, which each system
  reads. When no relative path joins the two folders (another drive), the
  link becomes the absolute path.
- Absolute links, the recorded SHA-256 and a save into the same folder do
  not change. A project that was never saved has no folder to read a
  relative link against, so its first save changes nothing.
- The rewrite is one history step (Everything Is a Command). It is written
  just before the file is written, and it goes into the history only when
  the save succeeds; the save then marks the history clean.
- A failed save puts the links back and leaves the history as it was: it
  adds no redo step and it keeps a pending one (review of PR #5076).
- Each rewritten link records the folder that its text is read against
  (`ModelSource::base`, never saved in the project file; `None` is the
  project folder, as before). The undo puts the old text back with the old
  folder, so the link still names its file while the window holds the new
  file. A live MCP save into another folder (the window keeps its own
  file) rewrites the shared links, and the window reads the same file
  through the recorded folder. `model_source::resolve` is the one reader;
  the window's link check uses it.
- The path work reads the file and the folder through the file system
  (`std::fs::canonicalize`) before it makes the relative text. A `..`
  after a symlink then keeps the meaning that the system gives it. When
  the file or the folder cannot be read, the link becomes the absolute
  path with its `..` kept.
- One law for each save door: the window (`State::save_project_path`) and
  the script and MCP save (`cam.save`, `save_project`) both call
  `model_link_rebase::save_rebased`. The status line of the window says how
  many links it wrote again.

**Dropped:**

- A message only ("the link is relative to the old folder"). It names the
  cause but leaves the user to fix each link by hand.
- Absolute links at each save. A project folder that moves as a whole (a
  copy to another computer, the catalog cases) needs relative links.
- A lexical fold of `.` and `..` (the first version of this PR). Across a
  symlink it changes the file that a link names.
- Absolute paths in the world, made relative only in the file. It changes
  each door that reads a link (get_job, the scripts) and the load of each
  project file; the recorded folder is one field on the link.
- A rewrite outside the history (`execute_ephemeral`). Then the undo of an
  earlier link command would bring back a text that names no file, and the
  change would be the one model field that the history does not see.

**Not exercised:** a project folder on Windows behind a junction or a
symlink. Windows folds `..` in the text before it follows the link, so
there a relative link from a canonical folder can differ from the path
the window joins. The tests cover Linux symlinks.

**Cost to change later:** small. The law is in one function and one
command; a setting for "absolute links" would be a branch in `link_from`.
