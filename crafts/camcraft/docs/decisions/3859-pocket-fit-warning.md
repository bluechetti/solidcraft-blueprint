## #3859 - Show the 2D Pocket fit warning on Geometry

Show the existing `pocket_fit_advice` text directly under the Geometry tabs,
where the user adjusts the pocket's containment. The UI and MCP use the same
advice for the committed operation.

This placement keeps the warning visible when the Geometry controls extend
below the scroll viewport. We considered putting it after the controls or
on another tab. At 1440 × 852, the baseline Geometry view clips after the
Containment row, and another tab would require an extra navigation step.

Moving the warning later would change its placement and the structural UI
test that locates it.
