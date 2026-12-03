## #3429 - Index the sampled rotary parity oracle

**What was decided.** Bucket the swept ball and oriented flute bounds in a
three-dimensional grid in the rotary parity test suite. Keep consecutive
sample indices as ranges in each bucket. Use the original distance calculation
in sample order, with a full scan for queries beyond the padding. The oracle
and its fast equivalence test live in the same integration test binary.

**Why.** Near the sweep, a bucket contains every sample that can tie or beat
the local minimum. The original calculation still controls the march distance,
the sphere/flute tie order, the standing clearance, and the sign probes. The
parity tests keep their existing tolerances and assertions.

**Considered and dropped.** A grid of centre-radius boxes alone would admit
many samples whose flutes point away from a probe. The actual projected flute
bounds cover the same reach with fewer candidates. For distant probes the
linear scan retains the original cutoff and exact positive distances.

**Cost to change later.** The grid constants and candidate policy are local to
the parity suite. Changing them requires rerunning the equivalence test and
the before-and-after timing of the named release binary.
