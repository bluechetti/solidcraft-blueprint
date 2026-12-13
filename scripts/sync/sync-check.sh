#!/bin/bash
# BluePrint upstream sync check (docs/blueprint/upstream-sync.md §8.1).
#
# Predicts each upstream merge, tries them in a throwaway worktree in the order core (via
# origin/scan-gaps), Dutchman, FieldCraft, CamCraft, PCBCraft, runs the §7 gates on the result and
# writes a report plus a preview.png. With BP_PUSH=1, and only when an upstream brought something
# new that merged, it pushes `sync/<date>` to the `blueprint` remote and opens a PR against
# bluechetti/solidcraft-blueprint main. It never pushes main, never merges a PR, never pushes or
# opens anything at the Crafts' or SolidCraft's upstreams, and never touches the main checkout's
# working tree.
#
#   scjob run bp-sync-try -- env BP_MODE=check scripts/sync/sync-check.sh     # dry run, no push
#   scripts/sync/nightly.sh                                                   # what launchd runs
#
# Modes (BP_MODE): predict = G0 only; check = G0 + trial merges + G1 (cargo check);
#                  full (default) = G0 + trial merges + G1 G2 G3 G4 G6.
# Bash 3.2 safe (macOS /bin/bash): no associative arrays, no `set -u` with empty arrays.

set -o pipefail
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin:$PATH"
export LANG=${LANG:-en_US.UTF-8}

REPO=${BP_REPO:-$HOME/Projects/SolidCraft-BluePrint}
VOL=${BP_VOL:-/Volumes/ProFixesBuild}            # APFS image on the T7, not the internal disk
WT=${BP_WT:-$VOL/bp-sync-wt}
export CARGO_TARGET_DIR=${BP_TARGET:-$VOL/bp-sync-target}   # dedicated, reused every night
export CARGO_INCREMENTAL=0
JOB=${BP_JOB:-bp-sync}
OUT=${BP_OUT:-$HOME/solidcraft-jobs/$JOB}
STATE=${BP_STATE:-$HOME/solidcraft-jobs/bp-sync-state}
MODE=${BP_MODE:-full}
PUSH=${BP_PUSH:-0}
BASE_REF=${BP_BASE:-blueprint/main}
CORE=${BP_CORE:-origin/scan-gaps}
PR_REPO=bluechetti/solidcraft-blueprint
MIN_INTERNAL_GB=${BP_MIN_INTERNAL_GB:-50}  # the Pro keeps >= 40 GB free; 10 GB margin
COLD_NEED_GB=${BP_COLD_NEED_GB:-90}        # free space needed to build into an empty target
WARM_NEED_GB=${BP_WARM_NEED_GB:-30}        # ... into the warm, reused target
TARGET_MAX_GB=${BP_TARGET_MAX_GB:-80}      # wipe the target when stale artifacts pile up past this
LEDGER=$REPO/docs/blueprint/patches.md
# label  remote  branch  name   (merge order: least carried first)
CRAFTS='dutchman craft-dutchman main Dutchman
fieldcraft craft-fieldcraft develop FieldCraft
camcraft craft-camcraft main CamCraft
pcbcraft craft-pcbcraft main PCBCraft'

case $MODE in predict|check|full) ;; *) echo "BP_MODE must be predict, check or full"; exit 2 ;; esac

DAY=$(date +%Y%m%d)
STAMP=$(date '+%Y-%m-%d %H:%M')
mkdir -p "$OUT" "$STATE" || exit 2
TMPD=$(mktemp -d "${TMPDIR:-/tmp}/bp-sync.XXXXXX") || exit 2
R=$OUT/report.md
rm -f "$OUT"/G*.log "$OUT/preview.png" "$OUT/pr-body.md"

log() { printf '[bp-sync %s] %s\n' "$(date +%H:%M:%S)" "$*"; }
put() { printf '%s' "$3" > "$TMPD/$1.$2"; }
get() { cat "$TMPD/$1.$2" 2>/dev/null; }
gb_free() { df -g "$1" 2>/dev/null | awk 'NR==2 {print $4}'; }

# ---- lock: one sync at a time (the nightly and a hand-started dry run share the worktree) ----
LOCK=$STATE/lock
if ! mkdir "$LOCK" 2>/dev/null; then
  pid=$(cat "$LOCK/pid" 2>/dev/null)
  if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
    { echo "# BluePrint sync check $STAMP"; echo; echo "Skipped: another sync (pid $pid) is running."; } > "$R"
    log "another sync is running (pid $pid)"; exit 0
  fi
  rm -rf "$LOCK"; mkdir "$LOCK" || exit 2
fi
echo $$ > "$LOCK/pid"

cleanup() {
  if [ -d "$WT" ] && [ "${BP_KEEP_WT:-0}" != 1 ]; then
    log "removing the worktree $WT"
    git -C "$REPO" worktree remove --force "$WT" 2>/dev/null || rm -rf "$WT"
    git -C "$REPO" worktree prune
  fi
  rm -rf "$CARGO_TARGET_DIR/debug/incremental" "$CARGO_TARGET_DIR/release/incremental" 2>/dev/null
  rm -rf "$TMPD" "$LOCK"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

cd "$REPO" || exit 2

# ---- fetch -----------------------------------------------------------------------------------
FETCH_NOTES=
fetch() { git fetch -q "$@" 2>"$TMPD/fetch.err" || FETCH_NOTES="$FETCH_NOTES- fetch \`$*\` failed: $(head -1 "$TMPD/fetch.err")
"; }
log "fetching"
fetch origin scan-gaps
fetch blueprint main
fetch upstream --tags                  # tags only matter for the Crafts' SolidCraft pins
while read -r c r b n; do fetch --no-tags "$r"; done <<EOF
$CRAFTS
EOF

BASE=$(git rev-parse -q --verify "$BASE_REF^{commit}") || { echo "no $BASE_REF"; exit 2; }
LOCAL_NOTE=
lm=$(git rev-parse -q --verify blueprint-main)
[ -n "$lm" ] && [ "$lm" != "$BASE" ] &&
  LOCAL_NOTE="Local \`blueprint-main\` ($(git rev-parse --short "$lm")) differs from \`$BASE_REF\`: $(git rev-list --count "$BASE..$lm") local commits not pushed, $(git rev-list --count "$lm..$BASE") behind. The trial uses \`$BASE_REF\`."

# ---- ledger lookup: which fork patches touch a file -------------------------------------------
ledger_rows() {  # $1 repo path -> "CAM1 (hook), ..."
  [ -f "$LEDGER" ] || return 0
  grep -F "\`$1\`" "$LEDGER" | awk -F'|' '{id=$2; k=$3; gsub(/^ +| +$/,"",id); gsub(/^ +| +$/,"",k); printf "%s%s (%s)", (n++?", ":""), id, k}'
}
fork_commits() {  # $1 upstream base  $2 repo path -> "P4 9a0839ab, ..."
  git log --format='%h %s' "$1..$BASE" -- "$2" | sed -n 's/^\([0-9a-f]*\) BluePrint \(P[0-9][0-9]*\).*/\2 \1/p' | paste -sd, - | sed 's/,/, /g'
}

# ---- pin check (§6): hold a Craft before a commit that pins SolidCraft past scan-gaps -----------
pin_check() {  # $1 label $2 upstream base $3 ref  -> sets PIN_TARGET, PIN_NOTE
  local base=$2 ref=$3 pins p obj first
  PIN_TARGET=$ref; PIN_NOTE=
  git diff "$base" "$ref" -- Cargo.toml '*/Cargo.toml' | grep -qE '^[-+][^-+].*(tangency-labs/solidcraft|solidcore|egui)' || return 0
  pins=$(git diff "$base" "$ref" -- Cargo.toml '*/Cargo.toml' | grep -E '^\+[^+].*tangency-labs/solidcraft' |
         sed -nE 's/.*(rev|tag) *= *"([^"]+)".*/\2/p' | sort -u)
  if [ -z "$pins" ]; then PIN_NOTE="PIN MOVED (solidcore/egui or untagged): taken; read §6 if it breaks"; return 0; fi
  for p in $pins; do
    obj=$(git rev-parse -q --verify "refs/tags/$p^{commit}" 2>/dev/null || git rev-parse -q --verify "$p^{commit}" 2>/dev/null)
    if [ -n "$obj" ] && git merge-base --is-ancestor "$obj" "$CORE"; then continue; fi
    first=$(git log --reverse --format=%H -S"$p" "$base..$ref" -- Cargo.toml '*/Cargo.toml' | head -1)
    [ -z "$first" ] && continue
    PIN_TARGET=$(git rev-parse "$first^")
    PIN_NOTE="PIN MOVED to SolidCraft \`$p\`, which $CORE does not have yet: held at $(git rev-parse --short "$PIN_TARGET"), the parent of $(git rev-parse --short "$first") (§6.3)"
    return 0
  done
  PIN_NOTE="PIN MOVED to SolidCraft $(echo $pins), already in $CORE: taken; drop the port patches it makes redundant (§6.2)"
}

# ---- G0: predict ----------------------------------------------------------------------------
predict() {  # $1 label  $2 ref  $3 subtree prefix ("" for core)
  local label=$1 ref=$2 prefix=$3 ubase n target out tree files f hunks rows fc
  ubase=$(git merge-base "$BASE" "$ref")
  n=$(git rev-list --count "$ubase..$ref")
  put "$label" ref "$ref"; put "$label" ubase "$ubase"; put "$label" waiting "$n"
  put "$label" head "$(git rev-parse "$ref")"
  if [ "$n" = 0 ]; then put "$label" pred "up to date"; return; fi
  target=$ref
  if [ -n "$prefix" ]; then
    pin_check "$label" "$ubase" "$ref"; target=$PIN_TARGET; put "$label" pin "$PIN_NOTE"
    if git merge-base --is-ancestor "$target" "$BASE"; then put "$label" pred "held (pin)"; return; fi
  fi
  put "$label" target "$(git rev-parse "$target")"
  put "$label" taking "$(git rev-list --count "$ubase..$target")"
  if [ -n "$prefix" ]; then
    out=$(git merge-tree --write-tree --name-only -Xsubtree="$prefix" "$BASE" "$target")
  else
    out=$(git merge-tree --write-tree --name-only "$BASE" "$target")
  fi
  tree=$(echo "$out" | head -1)
  files=$(echo "$out" | sed -n '2,/^$/p' | sed '/^$/d')
  if [ -z "$files" ]; then put "$label" pred "clean"; return; fi
  n=$(echo "$files" | wc -l | tr -d ' '); [ "$n" = 1 ] && put "$label" pred "1 file" || put "$label" pred "$n files"
  : > "$TMPD/$label.conflicts"
  while read -r f; do
    hunks=$(git show "$tree:$f" 2>/dev/null | grep -c '^<<<<<<<')
    rows=$(ledger_rows "$f"); fc=$(fork_commits "$ubase" "$f")
    printf -- '- `%s`: %s hunks. Ledger: %s. Fork commits: %s\n' "$f" "$hunks" "${rows:-none}" "${fc:-none}" >> "$TMPD/$label.conflicts"
  done <<EOF
$files
EOF
}

log "G0: predicting"
predict core "$CORE" ""
while read -r c r b n; do predict "$c" "$r/$b" "crafts/$c"; done <<EOF
$CRAFTS
EOF

LABELS="core $(echo "$CRAFTS" | awk '{printf "%s ", $1}')"
name_of() { [ "$1" = core ] && echo "SolidCraft core (scan-gaps)" || echo "$CRAFTS" | awk -v c="$1" '$1==c {print $4}'; }

# ---- disk guard -----------------------------------------------------------------------------
SKIP=
if [ "$MODE" != predict ]; then
  if [ ! -d "$VOL" ]; then
    SKIP="$VOL is not mounted"
  else
    if [ -d "$CARGO_TARGET_DIR" ]; then
      tgb=$(du -sk "$CARGO_TARGET_DIR" 2>/dev/null | awk '{printf "%d", $1/1048576}')
      if [ "${tgb:-0}" -gt "$TARGET_MAX_GB" ]; then
        log "target is ${tgb} GB, over ${TARGET_MAX_GB} GB: wiping it"; rm -rf "$CARGO_TARGET_DIR"
      fi
    fi
    rm -rf "$CARGO_TARGET_DIR/debug/incremental" "$CARGO_TARGET_DIR/release/incremental"
    need=$COLD_NEED_GB; [ -d "$CARGO_TARGET_DIR/debug/deps" ] && need=$WARM_NEED_GB
    vfree=$(gb_free "$VOL"); ifree=$(gb_free "$HOME")
    if [ "${vfree:-0}" -lt "$need" ]; then SKIP="only ${vfree} GB free on $VOL; this build needs ${need} GB"
    elif [ "${ifree:-0}" -lt "$MIN_INTERNAL_GB" ]; then SKIP="only ${ifree} GB free on the internal disk; keeping ${MIN_INTERNAL_GB} GB"
    fi
  fi
  [ -n "$SKIP" ] && log "skipping the trial and gates: $SKIP"
fi

# ---- trial merges ---------------------------------------------------------------------------
MERGED=
if [ "$MODE" != predict ] && [ -z "$SKIP" ]; then
  log "trial merges in $WT"
  if [ -d "$WT" ]; then git worktree remove --force "$WT" 2>/dev/null || rm -rf "$WT"; fi
  git worktree prune
  git worktree add -q --detach "$WT" "$BASE" || { SKIP="could not create the worktree $WT"; }
fi
if [ "$MODE" != predict ] && [ -z "$SKIP" ]; then
  cd "$WT" || exit 2
  for l in $LABELS; do
    target=$(get "$l" target); [ -n "$target" ] || continue
    ref=$(get "$l" ref); short=$(git rev-parse --short "$target"); taking=$(get "$l" taking)
    if [ "$l" = core ]; then
      opt=; desc=$(git describe --tags --abbrev=0 "$target" 2>/dev/null)
      msg="BluePrint: take scan-gaps ($short${desc:+, SolidCraft $desc})

Nightly trial merge (scripts/sync/sync-check.sh): $taking commits, no textual conflicts.

Upstream-Core: $CORE
Upstream-Commit: $target"
    else
      opt="-Xsubtree=crafts/$l"
      msg="BluePrint: take $(name_of "$l") $short ($ref, $taking commits)

Nightly trial merge (scripts/sync/sync-check.sh): no textual conflicts.
$(get "$l" pin)

Upstream-Craft: $l
Upstream-Commit: $target"
    fi
    if git -c rerere.enabled=false merge -q --no-ff --no-verify $opt -m "$msg" "$target" >"$TMPD/$l.merge" 2>&1; then
      put "$l" trial merged; MERGED="$MERGED $l"
    else
      put "$l" trial conflict
      git diff --name-only --diff-filter=U | sed 's/^/  - `/; s/$/`/' > "$TMPD/$l.trialfiles"
      git merge --abort 2>/dev/null; git reset -q --hard HEAD
    fi
  done
fi

# ---- gates (§7) -----------------------------------------------------------------------------
GATES=; GATE_FAIL=0
gate() {  # $1 name, rest = command
  local name=$1; shift
  log "$name: $*"
  if "$@" > "$OUT/$name.log" 2>&1; then GATES="$GATES$name PASS
"
  else GATES="$GATES$name FAIL
"; GATE_FAIL=1; fi
}
# A Craft's patch file: BluePrint's [patch] blocks, with eframe and egui-winit pointed at the
# Craft's own vendored copies where it carries them (PCBCraft's hold test seams core's lack; two
# egui-winit 0.37 sources cannot share one lockfile).
craft_patch() {
  local c=$1 p=$OUT/bp-patch-$1.toml k
  cp "$OUT/bp-patch.toml" "$p"
  for k in eframe egui-winit; do
    [ -f "$WT/crafts/$c/vendor/$k/Cargo.toml" ] &&
      sed -i '' -E "s#^$k = \{ path = \"[^\"]*\" \}#$k = { path = \"$WT/crafts/$c/vendor/$k\" }#" "$p"
  done
  echo "$p"
}
# Cargo leaves a patch unused while the Craft's lockfile holds another version of the package, so
# the SolidCraft crates its pin locked are updated onto the in-tree ones first (the lockfile is
# restored after the gates).
craft_resolve() {  # $1 craft, $2 patch file
  (cd "$WT/crafts/$1" && cargo tree --config "$2" -e normal --prefix none 2>/dev/null |
    grep -oE '^solidcraft-[a-z0-9-]+ v[0-9.]+ \(https://github.com/tangency-labs' | awk '{print $1}' | sort -u |
    xargs cargo update --config "$2")
}
craft_tests() { local c=$1 p; shift; p=$(craft_patch "$c"); craft_resolve "$c" "$p" && (cd "$WT/crafts/$c" && cargo test --config "$p" "$@"); }
# A Craft whose own SolidCraft pin cannot take the in-tree core (after craft_resolve cargo still
# uses none of the solidcraft-* patches) is skipped, with the reason in the report.
craft_gate() {  # $1 gate name, $2 craft, rest = cargo test args
  local name=$1 c=$2 p in_tree; shift 2
  if grep -q 'tangency-labs/solidcraft' "$WT/crafts/$c/Cargo.toml"; then
    p=$(craft_patch "$c")
    craft_resolve "$c" "$p" > /dev/null 2>&1
    in_tree=$(cd "$WT/crafts/$c" && cargo tree --config "$p" -e normal 2>/dev/null | grep -c "^.*solidcraft-[a-z-]* v[0-9.]* ($WT/crates")
    (cd "$WT/crafts/$c" && git checkout -q -- Cargo.lock 2>/dev/null)
    if [ "$in_tree" = 0 ]; then
      GATES="$GATES$name SKIP (its SolidCraft pin cannot take the in-tree core; the Craft builds in G1)
"
      return
    fi
  fi
  gate "$name" craft_tests "$c" "$@"
}
if [ "$MODE" != predict ] && [ -z "$SKIP" ]; then
  gate G1-build cargo check -p solidcraft -p blueprint-crafts --all-targets
  if [ "$MODE" = full ]; then
    gate G2-clippy cargo clippy -p blueprint-crafts -p solidcraft-ui-egui -p solidcraft-ui-text \
      -p solidcraft-ui-kit -p solidcraft-window-gpu -p solidcraft-engine --all-targets -- -D warnings
    gate G3-ui-egui cargo test -p solidcraft-ui-egui --lib -- workspace craft_ cam_link pcb_link
    gate G3-plugin cargo test -p solidcraft-engine --lib plugin
    gate G3-text cargo test -p solidcraft-ui-text
    gate G3-icons cargo test -p solidcraft-ui-kit icons
    # G4: each Craft's own tests on the in-tree core (BluePrint's [patch] blocks as cargo config).
    awk -v root="$WT" '/^\[/ {inpatch = ($0 ~ /^\[patch/)} inpatch {gsub(/path = "/, "path = \"" root "/"); print}' \
      "$WT/Cargo.toml" > "$OUT/bp-patch.toml"
    craft_gate G4-dutchman dutchman   -p dutchman-solidcraft
    craft_gate G4-fieldcraft fieldcraft -p fieldcraft-engine -p fieldcraft-io -p fieldcraft-geometry -p fieldcraft-ui-egui
    craft_gate G4-camcraft camcraft   -p camcraft-ui -p camcraft-kernel -p camcraft-geometry
    craft_gate G4-pcbcraft pcbcraft   -p pcbcraft-app -p pcbcraft-chrome
    git checkout -q -- 'crafts/*/Cargo.lock' 2>/dev/null
    gate G6-bundle cargo xtask bundle-plugins
  fi
  # A core merge can move Cargo.lock; keep cargo's own resolution (never hand-merged, §4.1).
  if [ -n "$MERGED" ] && ! git diff --quiet -- Cargo.lock; then
    cargo hakari generate > "$OUT/hakari.log" 2>&1
    git add -A Cargo.lock crates/workspace-hack 2>/dev/null
    git commit -q --no-verify -m "BluePrint: Cargo.lock and workspace-hack after the sync merges" && MERGED="$MERGED lock"
  fi
fi

# ---- report ---------------------------------------------------------------------------------
NEW=0
for l in $MERGED; do [ "$l" != lock ] && NEW=1; done
{
  echo "# BluePrint upstream sync check, $STAMP"
  echo
  echo "Mode \`$MODE\`. Base \`$BASE_REF\` $(git -C "$REPO" rev-parse --short "$BASE"). Core comes only through \`$CORE\`. Upstream wins on every conflict."
  [ -n "$LOCAL_NOTE" ] && { echo; echo "$LOCAL_NOTE"; }
  [ -n "$FETCH_NOTES" ] && { echo; printf '%s' "$FETCH_NOTES"; }
  [ -n "$SKIP" ] && { echo; echo "**Trial merges and gates skipped:** $SKIP."; }
  echo
  echo "## Upstreams"
  echo
  echo "| Upstream | Ref | Waiting | Predicted conflicts (G0) | Trial merge |"
  echo "|---|---|---|---|---|"
  for l in $LABELS; do
    echo "| $(name_of "$l") | \`$(get "$l" ref)\` $(git -C "$REPO" rev-parse --short "$(get "$l" head)") | $(get "$l" waiting) | $(get "$l" pred) | $(t=$(get "$l" trial); echo "${t:--}") |"
  done
  for l in $LABELS; do
    pin=$(get "$l" pin)
    if [ -s "$TMPD/$l.conflicts" ] || [ -n "$pin" ] || [ -s "$TMPD/$l.trialfiles" ]; then
      echo; echo "### $(name_of "$l")"
      [ -n "$pin" ] && echo "- $pin"
      [ -s "$TMPD/$l.conflicts" ] && cat "$TMPD/$l.conflicts"
      [ -s "$TMPD/$l.trialfiles" ] && { echo "- Trial merge conflicted (after the merges before it) in:"; cat "$TMPD/$l.trialfiles"; }
    fi
  done
  if [ -n "$GATES" ]; then
    echo; echo "## Gates (on the merges that went in)"; echo
    printf '%s' "$GATES" | while read -r g s; do
      if [ "$s" = PASS ]; then echo "- $g: PASS"; else
        echo "- $g: **FAIL** (\`$OUT/$g.log\`)"; echo '  ```'
        grep -E '^(error|warning: unused|test .* FAILED|failures:)' "$OUT/$g.log" | head -15 | sed 's/^/  /'
        tail -5 "$OUT/$g.log" | sed 's/^/  /'; echo '  ```'
      fi
    done
  fi
} > "$R"

# ---- push sync/<date> and open the PR (BP_PUSH=1 only) ----------------------------------------
RESULT=
safe_push() {  # $1 branch name under sync/. Refuses anything but the BluePrint repo's sync/*.
  local url; url=$(git remote get-url --push blueprint)
  case $1 in sync/*) ;; *) echo "refusing to push $1"; return 1 ;; esac
  echo "$url" | grep -qE 'github\.com[:/]bluechetti/solidcraft-blueprint(\.git)?$' || { echo "refusing to push to $url"; return 1; }
  git push -q blueprint "HEAD:refs/heads/$1"
}
KEY=$(for l in $MERGED; do [ "$l" = lock ] || echo "$l $(get "$l" target)"; done)
if [ "$PUSH" != 1 ]; then
  RESULT="No push (BP_PUSH=0)."
elif [ -n "$SKIP" ] || [ -z "$GATES" ]; then
  RESULT="No push: the gates did not run."
elif [ "$NEW" = 0 ]; then
  RESULT="No push: nothing new merged."
elif [ "$KEY" = "$(cat "$STATE/last-pushed" 2>/dev/null)" ]; then
  RESULT="No push: the same upstream commits are already in an open sync PR ($(cat "$STATE/last-pr" 2>/dev/null))."
else
  br=sync/$DAY
  git ls-remote --exit-code -q blueprint "refs/heads/$br" >/dev/null 2>&1 && br=sync/$DAY-$(date +%H%M)
  status="gates pass"; [ "$GATE_FAIL" = 1 ] && status="gates FAIL"
  conflicted=$(for l in $LABELS; do [ "$(get "$l" trial)" = conflict ] && name_of "$l"; done | paste -sd, - | sed 's/,/, /g')
  took=$(for l in $MERGED; do [ "$l" = lock ] || name_of "$l"; done | paste -sd, - | sed 's/,/, /g')
  title="Upstream sync $(date +%F): $took ($status${conflicted:+; conflicts left out: $conflicted})"
  {
    echo "Nightly upstream sync from the Pro. It merges only what went in without textual conflicts; each"
    echo "conflicting upstream is left out and listed below with the fork patches it hits. Resolve those"
    echo "with the \`blueprint-sync\` skill (upstream wins). Not merged automatically."
    echo; cat "$R"
    prev=$(gh pr list -R "$PR_REPO" --state open --json number,headRefName --jq '.[] | select(.headRefName | startswith("sync/")) | "#\(.number)"' 2>/dev/null | paste -sd' ' -)
    [ -n "$prev" ] && { echo; echo "Supersedes $prev (left open; close by hand)."; }
  } > "$OUT/pr-body.md"
  if safe_push "$br" > "$TMPD/push.err" 2>&1; then
    if url=$(gh pr create -R "$PR_REPO" -B main -H "$br" -t "$title" -F "$OUT/pr-body.md" 2>"$TMPD/gh.err"); then
      RESULT="Pushed \`$br\`; opened $url"
      echo "$KEY" > "$STATE/last-pushed"; echo "$url" > "$STATE/last-pr"
    else
      RESULT="Pushed \`$br\`, but \`gh pr create\` failed: $(head -2 "$TMPD/gh.err" | tr '\n' ' ')"
    fi
  else
    RESULT="Push of \`$br\` failed: $(head -2 "$TMPD/push.err" | tr '\n' ' ')"
  fi
fi
{ echo; echo "## Result"; echo; echo "$RESULT"; } >> "$R"

# ---- preview.png for the phone (Quick Look renders an HTML status card) -----------------------
html=$TMPD/bp-sync.html
{
  echo '<html><head><meta charset="utf-8"><style>body{font:22px -apple-system,Helvetica;margin:24px;background:#fff;color:#222}
  h1{font-size:30px;margin:0 0 4px} .m{color:#666;font-size:17px;margin-bottom:14px} table{border-collapse:collapse;width:100%}
  td{padding:7px 8px;border-bottom:1px solid #ddd} .ok{color:#1a7f37} .bad{color:#c62828;font-weight:600} .warn{color:#b26a00}</style></head><body>'
  echo "<h1>BluePrint sync</h1><div class=m>$STAMP &middot; $MODE &middot; base $(git -C "$REPO" rev-parse --short "$BASE")</div><table>"
  for l in $LABELS; do
    p=$(get "$l" pred); t=$(get "$l" trial)
    cls=ok; case "$p $t" in *file*|*conflict*) cls=bad ;; *held*) cls=warn ;; esac
    echo "<tr><td>$(name_of "$l" | sed 's/ (scan-gaps)//')</td><td>$(get "$l" waiting) new</td><td class=$cls>$p${t:+ / $t}</td></tr>"
  done
  printf '%s' "$GATES" | while read -r g s; do
    cls=ok; [ "$s" = PASS ] || cls=bad; echo "<tr><td>$g</td><td></td><td class=$cls>$s</td></tr>"
  done
  [ -n "$SKIP" ] && echo "<tr><td colspan=3 class=warn>skipped: $SKIP</td></tr>"
  echo "</table><p class=m>$(echo "$RESULT" | sed 's/`//g')</p></body></html>"
} > "$html"
if qlmanage -t -s 1000 -o "$TMPD" "$html" >/dev/null 2>&1 && [ -f "$html.png" ]; then
  cp "$html.png" "$OUT/preview.png"
fi

log "report: $R"
cat "$R"
[ "$GATE_FAIL" = 1 ] && exit 1
exit 0
