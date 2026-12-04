# CLIAS for Rust

This dependency-free crate serves the list, read, and directory operations
defined by the [CLIAS specification](https://github.com/demerphq/clias). It
supports Rust 1.77 and later.

Use the application's argument parser to identify CLIAS options. Pass the
arguments without the executable name, a catalog of `Skill` values, and a
stdout writer to `clias::write_response`. On error, report the returned error
on stderr and exit nonzero. Supply valid `SKILL.md` documents and their
original contents. The crate checks the names, listing descriptions, and
supporting-file paths.

The crate and its conformance fixtures are released under
[the Unlicense](LICENSE).
