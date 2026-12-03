## #3919 - Holder library: HSK-A100 and HSK-A50 holders (sixth slice)

**What was decided.**

1. **HSK-A100 and HSK-A50** (DIN 69893-1 form A, ISO 12164-1) join the
   built-in holder library as two more HSK tapers, in
   `crates/tools/src/holder_library_hsk.rs`, after HSK-E32. As for the
   other HSK sizes, the plane face of the flange is the gauge line (no
   standoff), and the collar (f1) is drawn as a full cylinder at d1.
2. **The entries.**

   | Taper | ER chucks (default gauge) | Weldon bores (default gauge) |
   |---|---|---|
   | HSK-A100 | ER16-ER50 (100) | 6-20 mm, 1/4-3/4 in (100) |
   | HSK-A50 | ER16-ER32 (80) | 6-16 mm, 1/4-1/2 in (70) |

   HSK-A100 has the Ø100 flange of BT50, so it takes the BT50 cut: each
   ER size but ER11, and each Weldon bore. HSK-A50 has the Ø50 flange of
   SK30, so it takes the SK30 cut: ER16-ER32 and the bores up to 16 mm
   and 1/2 in. The Ø63 ER40 nut and the Ø52 body of the 20 mm bore are
   wider than a Ø50 collar. The metric bores come first, as on the
   other HSK tapers.
3. **The default gauge lengths** are start values. The user sets the
   gauge length of the real holder. 100 is the library's 50-taper value
   (the same flange). For A50, 80 (ER) and 70 (Weldon) are between the
   A63 values (100 / 80) and the E40 values (70 / 65). Each is longer
   than the shortest body that the outline law can draw, so each entry
   draws.
4. **Both are spindle mounts.** `SPINDLE_MOUNTS` (camcraft-post) lists
   them after HSK-E32, in the library's taper order. The app test
   `every_library_taper_is_a_spindle_mount` used "HSK-A100" as the
   example of a mount that the library does not have. It now uses
   "HSK-A125".
5. **The picker** shows two more grouped rows, "HSK-A100 Weldon" and
   "HSK-A50 Weldon", after "HSK-E32 Weldon". `ConnectionCode` already
   parses both names (HSK sizes 25-160).

### Dimension table (mm)

| Taper | Flange Ø (d1) | Collar f1 | Taper gauge Ø (d2) | Taper length l1 |
|---|---|---|---|---|
| HSK-A100 | 100 | 29 | 75 | 50 |
| HSK-A50 | 50 | 26 | 38 | 25 |
| HSK-A63 (check) | 63 | 26 | 48 | 32 |

The A63 row of the same tables gives the values that the library already
has (slice 1). This confirms the column meanings.

Sources (the standard's table as tooling makers reproduce it; the
standard itself was not read):
- Haimer, "Hollow taper shank DIN 69893 HSK-A, HSK-E, HSK-F" product
  page, HSK-A table (DIN 69893-1): HSK-A50 D1 50, D3 38.009, L1 25, L3
  26; HSK-A63 D1 63, D3 48.010, L1 32, L3 26; HSK-A100 D1 100, D3
  75.013, L1 50, L3 29.
  https://haimer.com/en/products/tool-holders/hollow-taper-shank-din-69893-hsk-a,-hsk-e,-hsk-f
- GDP Tooling, "Identifying HSK Tool Holder Interface", DIN 69893-1
  table: row 100 (d1 100, l1 50, f1 29); row 50 (l1 25, f1 26, d9 max
  42). https://gdptooling.com/identifying-hsk-tool-holder-inferface/

Conflict, and how it was settled: the GDP row 50 gives d1 "59". Haimer
gives D1 50. The HSK size number is d1 in each other row of both
tables (32, 40, 63, 80, 100), and d9 max of row 50 is 42. Thus 59 is a
misprint, and the library records Ø50.

The taper gauge Ø is recorded at the nominal size (75, 38), as for A63
in slice 1. The taper is inside the spindle and is not drawn, so this
value does not change the outline. f1 and d1 are recorded at the full
table values, not rounded.

**Why.** HSK-A100 is the HSK size of most large machining centres, and
HSK-A50 is a common size on smaller high-speed machines. Without these
entries a user with such a spindle had to draw each holder by hand, and
the collision checks judged a hand-made shape. The values come from the
same published tables as the HSK sizes of slice 1, so this was the
smallest family with a published source that was still missing. The
families in the issue's "then" list (NMTB, Morse, TG, hydraulic and
milling chucks, R8, ISO 20/25) still have no published table that gives
the numbers of the `Taper` record.

**Considered and dropped:**
- **HSK-E50.** The Haimer HSK-E table gives D1 "42" for E50, and GDP
  gives d1 50. The two sources disagree, so E50 waits for a third
  source.
- **HSK-A80, HSK-A125, HSK-A40, HSK-E25, HSK-F80.** Less common. The
  tables have their rows (Haimer: A80 D1 80 L3 26; A125 D1 125 L3 29;
  E25 D1 25 L3 10; F80 is a maker-specific row). They can be the next
  HSK slice.
- **Shrink-fit chucks on HSK-A100 and HSK-A50.** The DIN 69882-8 table of
  slice 2 was not read for these two sizes. Left out.

**Cost to change later.** Low. Each taper is one `Taper` const. The
entries are one `family()` call each. A tool that references a library
holder by name reads the new numbers on the next load.
