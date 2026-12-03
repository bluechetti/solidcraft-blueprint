## #4606 - Port the over-count snap from side/path-kernel to main

**Decided.** Main takes the two side-branch commits of the fix without a
change: 22756f5b7 (PR #4751, the rim-step snap and the stated tolerance) and
07d1b4282 (the import from the `engage` module, for clippy). The decision
file `4606-over-count-tolerance.md` comes over with the same bytes.

**Why.** On m3 (macOS ARM64), five `kernel_laws` tests on main failed with
the same `over` counts as on the side branch. The law measure on main is the
same code as on the side branch before #4751. The `k3_load` first column
also moved on m3 (3634 against 3507). That column is the law measure of the
kernel path without load control, so the same snap fixes it. After the port,
all 33 tests of `kernel_laws` pass on m3, and the pinned Linux tables do not
change. With the same bytes on the two branches, the later merge of
`side/path-kernel` into `main` takes these files with no conflict.

**Dropped.**
- The #4619 helix test of `measure_units.rs` that the side commit also
  carries in its context. It tests side-branch work and is not on main.
- A new fix written for main. It would differ from the side branch and give
  a conflict at the side-branch merge.
- An edit of `4606-over-count-tolerance.md` for the port. That also gives an
  add/add conflict at the side-branch merge, so this note is a file of its
  own.

**Not in scope.** The light twin `fig8_pocket_kernel_baseline_light`
(`moves=2502` on m3, golden 2508) compares generated toolpath output, not
the law measure. This port does not change it.
