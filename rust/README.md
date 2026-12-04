# CLIAS for Rust

This crate serves the list, read, and directory synchronization operations
defined by the [CLIAS specification](https://github.com/demerphq/clias). It
supports Rust 1.77 and later.

Use the application's argument parser to identify CLIAS options. Pass the
arguments without the executable name, a `Catalog` with a stable producer
identity and its `Skill` values, and a stdout writer to
`clias::write_response`. Report any returned error on stderr and exit nonzero.
Supply valid `SKILL.md` documents, their `metadata.version` strings, and their
original contents. The crate checks names, descriptions, and supporting paths,
and uses JSON and SHA-256 for installation manifests.

The crate and its conformance fixtures are released under
[the Unlicense](LICENSE).
