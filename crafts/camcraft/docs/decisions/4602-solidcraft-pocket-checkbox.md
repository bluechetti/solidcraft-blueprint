## #4602 - Reuse the SolidCraft checkbox on Pocket Feeds

Use the #4601 adapter for Pocket → Feeds → Climb milling. Keep the existing
row, draft, Apply and Undo behavior. Leave the other operation controls
on their current renderers. Reuse the adapter's disabled-input test and
keep the Contour test. The Pocket test also checks that switching back to
Contour leaves the two operations independent.

Start from the verified local #4601 pilot. Merge upstream
`749e2c66f286423ee12321659d2d6a59e119bf91` before the Pocket change. This
merge is the gate base: `17b637a11f68f25971c4f6915a7216aab61ec0ce`.
Its four upstream paths were disjoint from the pilot changes. Use the same
63 public archive files and external SolidCraft checkout as #4601. Keep
the branch local until source access and redistribution are resolved.

Verify the Pocket behavior and 1280×720 layout tests, the existing Contour
behavior test, and the shared checkbox test. For review evidence, use the
same Pocket project, selected operation, Feeds scroll, checkbox state,
pane width and scale on the gate base and the final head. Capture the full
Properties pane at 1366×768 in both themes: `pocket-feeds-dark-before.png`,
`pocket-feeds-dark-after.png`, `pocket-feeds-light-before.png`, and
`pocket-feeds-light-after.png`. Keep these images local while publication
is blocked.
