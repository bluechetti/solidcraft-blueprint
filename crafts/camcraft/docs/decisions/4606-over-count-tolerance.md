## #4606 - The `over` count of the law measures snaps to the rim step

**Decided.** The law measure (`crates/motion/tests/common/law_measure/engage.rs`)
decides "over the limit" and "full width" on the engagement angle snapped to
the rim step of the meter (2.5 degrees), with a stated tolerance
`LIMIT_TOL_DEG = 1e-6` degrees at the cap (`limit + one step`). An angle at
the cap is not over it.

**Why.** The rim meter counts whole rim samples, so the angle is a whole
number of steps. The measure gets it back through `r (1 - cos theta)` and
`acos`, which adds a few ulps. The sign of that error depends on the libm
(macOS ARM64 against Linux x86_64). With a limit that is a whole number of
steps, many feeds sit exactly at the cap, and the raw compare `deg > cap`
counted them on m3 and not on Linux (2D Pocket, disc Inside: 46 against 20).
After the snap the angle is exact, so the count is the same on each
platform. The pinned Linux tables do not change: on Linux the raw angles at
the cap were all at or below it.

**Kept as it is.** The `worst` reading stays on the raw angle. Its snap would
put each worst angle at an exact half degree (for example 122.5), and the
row formats it with `{:.0}` (half to even) while `k3_load` uses `round()`
(half away from zero). That changes pins (122 -> 123, 173 -> 172) with no
gain on m3, where `worst` already agrees. A worst angle at an exact half
step can still round differently on a platform; if m3 shows that, snap it and
pin one rounding rule.

**Not changed.** `crates/pathkernel/src/load/`: its load is
`(1 - cos phi) / 2` from an integer touch count and a rotation table made
with `*`, `+`, `-` only, and its cap is `limit * (1 + PLAN_TOL)`. These are
exact IEEE operations, the same on each platform, and Rust does not fuse
them. The kernel's own reading tests (`k6_pocket`, `k3_load`) fail on m3
through the same law measure, not through the kernel.

**Dropped.** A tolerance alone (no snap): it fixes the cap, but the angle
stays platform-dependent for other uses. Rounding `ae` before `acos`: it
needs a cell-size rule and is less direct than the step snap.

**Cost to change.** Small: one helper in `engage.rs` and its unit test
`measure_units::the_over_count_is_the_same_when_the_load_moves_by_a_few_ulps`.
