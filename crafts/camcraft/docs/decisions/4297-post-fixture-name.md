## #4297 - Name fixtures in the post refusal

After the live gate reports a fixture hit, replay one box at a time using the
checked path, frame and mesh eligibility. Append each name that reproduces the
move and tool band. If every box can be checked, a hit that appears only with
multiple boxes is reported as joint. Incomplete attribution is reported as
unknown.

The viewport's cached attribution was considered. Its warning can come from an
earlier path or fixture position, and a pattern copy uses a translated path.
Replaying the checked inputs keeps the name tied to the refusal. A future
change to warning granularity would require updates to the comparison and the
post diagnostic tests.
