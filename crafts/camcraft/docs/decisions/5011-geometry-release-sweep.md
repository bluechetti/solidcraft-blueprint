## #5011 - Run the geometry sweep in the release gate

Add geometry to the heavy crate list. The release gate uses this list to
find ignored tests and run them in release mode. The heavy tier also uses
the list when it plans tests for a geometry change.

Keep the sweep in the geometry crate. Moving it to another crate would
move a test away from the code it checks. The sweep stays ignored in
ordinary test runs.

The release plan gains a geometry build and test steps. To remove that cost
later, change the heavy crate list and decide where the sweep will run.
