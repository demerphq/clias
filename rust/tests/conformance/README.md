# CLIAS draft 0.3 conformance fixtures

This catalog has two skills in the order shown in `listing.tsv`. The listing
is the expected ASCII stdout using LF terminators. For reader tests, derive
CRLF and CR variants by replacing each LF with the chosen delimiter.

- List the catalog and compare stdout to `listing.tsv`.
- Read `example` or `other` and compare stdout byte for byte with that skill's
  `catalog/<name>/SKILL.md`.
- Write `example` with producer identity `example.test/clias`. Expect the
  `example/` subtree from `catalog/`, plus `.clias-install.json` matching the
  JSON value in `manifest-example.json`.
- Write `ALL` to a new directory. Expect both skill subtrees and a manifest in
  each. Repeat the write and verify that the skill files remain untouched.
- List an empty catalog. Expect empty stdout. Write its `ALL` to a new
  directory and expect the directory to be empty.
- Synchronize with `update/example/` as the incoming `example` skill. Its
  opaque version is `revised`. Verify that `data/input.bin` is removed and
  `references/note.txt` is installed. Synchronize back to `catalog/example/`
  and verify the original files return. Keep the `other/` subtree byte-identical.
- Edit, remove, or add an installed skill file and verify that an update
  reports a conflict. Repeat with a different producer identity, a missing
  manifest, or changed incoming contents at the same version.

For `invalid-options.tsv`, split each row on TAB to get an argument vector.
Replace `<DIR>` with a native path to an absent directory under an existing
parent. Each row must exit nonzero, report a diagnostic on stderr, produce
empty stdout, and leave `<DIR>` absent.
