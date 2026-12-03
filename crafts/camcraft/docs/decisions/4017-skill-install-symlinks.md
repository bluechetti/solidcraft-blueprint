## #4017 - Refuse symbolic links in skill install paths

Check the named base and each entry below it with `symlink_metadata` before
creating directories or writing the skill. Check from the base toward the
file so the command can name the first link in that part of the path.
`--force` still replaces a regular file.

Checking the file alone would miss links in its parent directories. Checking
above the named base would refuse installations beneath linked system
directories such as `/tmp` on macOS. Resolving the full path first would hide
links at or below the base. Inspect every `..` in the base path before making
directories. Creating a missing directory before `..` could expose an
unchecked part of the path.

These checks cover links present during inspection. Preventing another
process from replacing a checked directory would need platform-specific
operations that keep the directory open while writing.
