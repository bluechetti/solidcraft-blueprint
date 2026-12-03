## #3919 - Holder library: HSK-A80, HSK-A125, HSK-A40 and HSK-E25 holders (seventh slice)

**What was decided.**

1. **HSK-A80, HSK-A125, HSK-A40** (DIN 69893-1 form A) and **HSK-E25**
   (form E) join the built-in holder library as four more HSK tapers, in
   `crates/tools/src/holder_library_hsk.rs`, after HSK-A50. As for the
   other HSK sizes, the plane face of the flange is the gauge line (no
   standoff), and the collar (f1) is drawn as a full cylinder at d1.
2. **The entries.**

   | Taper | ER chucks (default gauge) | Weldon bores (default gauge) |
   |---|---|---|
   | HSK-A80 | ER16-ER50 (100) | 6-20 mm, 1/4-3/4 in (90) |
   | HSK-A125 | ER16-ER50 (120) | 6-20 mm, 1/4-3/4 in (120) |
   | HSK-A40 | ER11-ER25 (70) | 6-12 mm, 1/4-1/2 in (65) |
   | HSK-E25 | ER11, ER16 (50) | 6 mm, 1/4 in (50) |

   - HSK-A80: the Ø80 collar is wider than the Ø78 ER50 nut, so A80
     takes the A100 cut: each ER size but ER11, and each Weldon bore.
   - HSK-A125 takes the A100 cut too.
   - HSK-A40 has the d1, f1 and d2 of HSK-E40, so it takes the E40 cut.
   - HSK-E25: ER11 and ER16, and the two bores whose Ø25 body fits the
     Ø25 collar. The ER16 nut is drawn at Ø32, wider than the collar, as
     the ER20 nut on HSK-E32 is. The drawn nut is never smaller than the
     steel.
3. **The default gauge lengths** are start values. The user sets the
   gauge length of the real holder.
   - A80 uses 100 (ER) and 90 (Weldon), between the A63 values (100 /
     80) and the A100 values (100 / 100).
   - A125 uses 120. Its Ø125 collar needs a flare that is 12.5 mm longer
     than on A100.
   - A40 uses the E40 values (70 / 65).
   - E25 uses 50, shorter than E32 (60).
   - Each length is longer than the shortest body that the outline law
     can draw. The listing pin asserts `min_gauge() <= gauge_len` for
     each new entry.
4. **All four are spindle mounts.** `SPINDLE_MOUNTS` (camcraft-post)
   lists them after HSK-A50, in the library's taper order. The app test
   `every_library_taper_is_a_spindle_mount` used "HSK-A125" as the
   example of a mount that the library does not have. It now uses
   "HSK-A160".
5. **The picker** shows four more grouped rows, "HSK-A80 Weldon",
   "HSK-A125 Weldon", "HSK-A40 Weldon" and "HSK-E25 Weldon", after
   "HSK-A50 Weldon". `ConnectionCode` already parses the four names (HSK
   sizes 25-160).

### Dimension table (mm)

| Taper | Flange Ø (d1) | Collar f1 | Taper gauge Ø (d2) | Taper length l1 |
|---|---|---|---|---|
| HSK-A80 | 80 | 26 | 60 | 40 |
| HSK-A125 | 125 | 29 | 95 | 63 |
| HSK-A40 | 40 | 20 | 30 | 20 |
| HSK-E25 | 25 | 10 | 19 | 13 |
| HSK-A100 (check) | 100 | 29 | 75 | 50 |
| HSK-E40 (check) | 40 | 20 | 30 | 20 |

The A100 and E40 rows of the same tables give the values that the
library already has (slices 1 and 6). This confirms the column meanings.

Source (the standard's table as a tooling maker reproduces it; the
standard itself was not read):
- Haimer, "Hollow taper shank DIN 69893 HSK-A, HSK-E, HSK-F" product
  page. https://haimer.com/en/products/tool-holders/hollow-taper-shank-din-69893-hsk-a,-hsk-e,-hsk-f
  - HSK-A table (DIN 69893-1): HSK-A40 D1 40, D3 30.007, L1 20, L3 20;
    HSK-A80 D1 80, D3 60.012, L1 40, L3 26; the row labelled "HSK-125"
    D1 125, D3 95.016, L1 63, L3 29.
  - HSK-E table: HSK-E25 D1 25, D3 19.006, l1 13, l3 10.

The "HSK-125" row is in the HSK-A table, between HSK-A100 and the end of
the table, and its other cells follow the form A series. The library
reads it as HSK-A125.

The taper gauge Ø is recorded at the nominal size (60, 95, 30, 19), as
for each other HSK size. The taper is inside the spindle and is not
drawn, so this value does not change the outline. d1 and f1, which the
outline draws, are recorded at the full table values, not rounded.

**Why.** These are the remaining sizes of the Haimer HSK-A and HSK-E
tables that have each number a `Taper` needs and that no second source
contradicts. HSK-A80 and HSK-A125 are used on medium and large machining
centres, HSK-A40 and HSK-E25 on small high-speed spindles. Without these
entries a user with such a spindle had to draw each holder by hand.

**Considered and dropped:**
- **HSK-E50.** The Haimer HSK-E table gives D1 "42" for E50 (D2 max is
  also 42), and GDP Tooling gives d1 50. The two sources disagree, so
  E50 waits for a third source.
- **HSK-F80.** The Haimer row is "HSK-F80 Makino", a maker-specific row,
  not a DIN 69893-6 size. Left out.
- **HSK-A32.** The Haimer table has this row (D1 32, D3 24.007, L3 20),
  with the same numbers as HSK-E32. It was not on the slice list. It can
  be added in one line in a later slice.
- **Shrink-fit chucks on the four new tapers.** The DIN 69882-8 table of
  slice 2 was not read for these sizes. Left out.

**Cost to change later.** Low. Each taper is one `Taper` const. The
entries are one `family()` call each. A tool that references a library
holder by name reads the new numbers on the next load.
