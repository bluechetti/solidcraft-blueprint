## #4200 - rayon in the kernel, for the deviation sweep

**What was decided.** `crates/kernel` takes `rayon = { workspace = true }`
(external crate, already in `Cargo.lock` through `camcraft-app` and
`solidcore-tess`). The STEP machining-mesh deviation sweep
(`camcraft_kernel::mesh_deviation::measure_inner`) measures a plan's faces
on a private rayon pool with 8 MiB worker stacks
(`camcraft-kernel-sweep-*`), one thread per available core. Imported items:
`rayon::prelude::*` (`IntoParallelRefIterator`, `ParallelIterator` for
`map`/`collect`), `rayon::ThreadPool`, `rayon::ThreadPoolBuilder`,
`rayon::current_thread_index` is not used (kept out). The sweep keeps its
serial fold: rayon's collect returns the per-face results in face order,
and the maxima and the worst-face tie-break are folded serially, exactly as
before.

**Why.** The rotor import's last serial hot spot is the final full
deviation sweep (~117 s of ~423 s, #4200). Faces are independent: each
carries its own running gate, sample count and local state, and the only
shared state is the refinement budget, which becomes one `AtomicUsize`
with the serial global cap. As long as a plan's total refinement demand is
under `MAX_REFINE_SAMPLES`, every reservation the serial sweep granted is
granted here, every refine decision is the serial one, and the sweep
output is identical; the rotor sweep is measured under the cap. A private
pool with 8 MiB stacks mirrors `solidcore-tess`: the evaluator and its
projections recurse, and Rust starts non-main threads with 2 MiB.

**Considered and dropped.**
- A per-face budget slice (`MAX_REFINE_SAMPLES` / thread count): it
  shrinks every face's allowance below what the serial cap grants, which
  loosens bounds on sweeps that never touch the cap - the judged figure
  could rise and flip a verdict to refusal. Dropped for that.
- Parallelising inside a face: the per-face running gate makes the
  refinement adaptive in triangle order; splitting it changes decisions
  with no extra parallelism to gain (faces are the unit with real work).
- Reusing solidcore-tess's pool: its `par` module is private to that
  crate.

**What it costs to change later.** Any change to the budget's meaning
(spread, split, or a per-face cap) must re-check the "verdict identical"
property: more refinement samples always give a tighter (never smaller)
bound, so any scheme that can take samples away from a face serial would
have given them can only loosen - never tighten past the truth - but it
can change a pass to a refusal. The pinned rotor reading in
`tests/mesh_deviation_bench.rs::rotor_step_profile_bench` guards the
identity in practice.
