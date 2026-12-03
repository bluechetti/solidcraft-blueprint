## #3806 - Locate the worst-gap vertex in a STEP refusal

Report the worst-gap vertex in millimetres in the refusal from the healed
STEP body. The coordinates are already available from the gap check and give
the user a point to inspect in the model.

The healed body has no reliable map to the input edge indices. Reporting an
input edge index later would require a mapping through healing and a fixture
that verifies it when healing changes the edges.
