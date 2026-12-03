## #4678 - Post-merge scripts preserve incidents and site gate inputs

Use the issue search's `sort:created-desc` qualifier to select the newest matching incident, and stop reporting when the marker issue body cannot be read. Treat all `site/` paths as post-merge gate inputs. Update the runner guidance to describe one run per main push without cancellation.

This keeps older and newer run order checks tied to the newest issue and prevents a failed read from replacing the incident body with a marker alone. The site test step declares `site/` as an input, so changes there must keep the post-merge gate. The current workflow gives each push its own run.

The alternative was to let API result order choose the marker issue and to keep the broad `site/*` docs-only exemption. Those choices could hide the newest incident or skip a gate input. To change this later, update both the report script tests and the post-merge skip fixtures, then align them with the site-step inputs and workflow concurrency rule.
