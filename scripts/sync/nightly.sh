#!/bin/bash
# Nightly BluePrint upstream sync, started by launchd at 03:30 on the Pro
# (scripts/sync/com.bluechetti.bp-sync-nightly.plist, installed in ~/Library/LaunchAgents).
# It runs sync-check.sh as the scjob job `bp-sync-nightly`: full gates, and BP_PUSH=1, so it may
# push `sync/<date>` to the `blueprint` remote and open a PR against main when something new merged.
# scjob refuses to start while last night's job is still running.
#   Report:  ~/solidcraft-jobs/bp-sync-nightly/report.md   Phone: .../bp-sync-nightly/preview.png
REPO=${BP_REPO:-$HOME/Projects/SolidCraft-BluePrint}
exec "$HOME/solidcraft-jobs/bin/scjob" run bp-sync-nightly --cwd "$REPO" -- \
  /usr/bin/env BP_JOB=bp-sync-nightly BP_MODE=full BP_PUSH=1 /bin/bash "$REPO/scripts/sync/sync-check.sh"
