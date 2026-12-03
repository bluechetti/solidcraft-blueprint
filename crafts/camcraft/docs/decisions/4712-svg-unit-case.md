## #4712 - SVG length unit case

We compare SVG length suffixes ASCII-insensitively at the length parser. This preserves the original suffix in unknown-unit errors and keeps the existing conversions unchanged.

We considered normalizing the full attribute or document, but dropped it because it would widen the change and could alter SVG names. The parser-only decision is easy to change later if more CSS token rules require it.
