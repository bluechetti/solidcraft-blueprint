## #3597 - Example guide heights and AWT of the Sodick starter files

**What was decided.** PR #5168 fixes #3597 only. It does not fix #3596
(the in-app warning for an EXAMPLE condition row), although bundle #4672
asks for one PR for the two members. #3596 stays open as its own work
under #4672.

**Why.** #3597 is a machine-file key and a program comment in the wire
posts. #3596 needs a post diagnostic class that does not block the post,
and the app must show it. That is a change of the post result and of the
app, with its own tests. The two changes share no code: the example mark
of a condition row is its `notes` text, and the mark of #3597 is the new
key `edm.example_values`. One PR for the two would double the review and
hold the #3597 warnings until the app work is done.

**Considered and dropped.**
- Add #3596 to this PR: dropped for the reasons above.
- Keep the text "This PR does not close #3596" in the PR body: dropped.
  GitHub reads "close #3596" in that text as a closing keyword, and the
  merge would close #3596 without its fix.

**Cost to change later.** None. A later PR for #3596 can read
`edm.example_values` too, if the app warning must also name the marked
guide heights and AWT.
