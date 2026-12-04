# CLIAS draft 0.2 conformance fixtures

This catalog has two skills in the order shown in `listing.tsv`. The listing
is the expected ASCII stdout using LF terminators. For reader tests, derive
CRLF and CR variants by replacing each LF with the chosen delimiter.

- List the catalog and compare stdout to `listing.tsv`.
- Read `example` or `other` and compare stdout byte for byte with that skill's
  `catalog/<name>/SKILL.md`.
- Write `example` to a new directory. Expect exactly the `example/` subtree
  from `catalog/`, including the binary supporting file.
- Write `ALL` to a new directory. Expect exactly the two skill subtrees.
- List an empty catalog. Expect empty stdout. Write its `ALL` to a new
  directory and expect the directory to be empty.

For `invalid-options.tsv`, split each row on TAB to get an argument vector.
Replace `<DIR>` with a native path to an absent directory under an existing
parent. Each row must exit nonzero, report a diagnostic on stderr, produce
empty stdout, and leave `<DIR>` absent.
