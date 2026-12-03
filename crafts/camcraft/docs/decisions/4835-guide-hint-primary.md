## #4835 - Guide navigation: the "not yet" reason is a neutral hint, Next / Finish is primary

**What was decided.**

- The shared guide navigation (`crates/ui/src/egui_app/layout/guide.rs`)
  shows the reason why the user cannot go on as wrapped text in the
  theme's `text_dim` ink. It no longer uses `error_text` (the error ink
  and the Copy context menu). The error ink stays for `finish_error`, which
  each guide draws itself.
- Back, Next / Finish and Cancel are drawn through `layout::action_bar`.
  Next / Finish is `ActionKind::Primary` (accent fill, `contrast::on_fill`
  text); Back and Cancel are `Secondary`. The disabled hover texts stay:
  "This is the first step." on Back, the reason on Next / Finish.
- Both guides (New setup, New tool) change together, because they share
  the one function.

**Why.** The UI review of #4614 found that a step that is not complete
yet read as a failure, and that the forward action had no weight in the
bar. The action bar is the shared pattern for the primary action of a
page (op page, home, post dialog).

**Considered and dropped.**

- `layout::form::hint` / `consequence`: these draw small weak text (or a
  tooltip). The reason is the one thing that tells the user what to do
  next, so it stays at body size in the readable dim ink.
- The warning ink (`warn_fg_color`): a step that is not complete is not
  a warning either.
- `ActionKind::Destructive` for Cancel: Cancel discards only the draft of
  the guide; the document does not change, so it is not destructive.

**Cost to change later.** One function in `guide.rs`; the two UI tests
pin the ink and the fill.
