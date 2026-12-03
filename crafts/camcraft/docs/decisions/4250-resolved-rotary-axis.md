## #4250 - Show the resolved rotation axis in Passes

Show the source, point in the setup frame, and unit direction in the rotary operation's Passes tab. Read the current draft so the user can check a source or axis edit before applying it. Display the point in the document's length units. When the axis cannot resolve, show “Unavailable”.

Use the existing stated-line judgment and free fit. Cache the display result by the draft source and axis, setup, work offset, machine lines, and mesh identity and pose. A still frame can read the result without running the fit again.

We considered reading the saved toolpath. That would require generation before the user could see the axis, and a draft edit could leave the display out of date. Moving the readback later would change the editor layout. The editor owns the cache.
