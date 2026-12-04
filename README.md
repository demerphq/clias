# CLIAS — Command Line Interface Agent Skills

**Specification draft 0.3**

CLIAS is a language-independent convention for command-line tools to expose
Agent Skills. An agent can list the skills a tool ships and read the relevant
`SKILL.md` files directly from stdout. The installed executable provides the
instructions for its own version. Skill files follow the
[Agent Skills specification](https://agentskills.io/specification).

```sh
git-compose-commit --agent-usage-list-skills
git-compose-commit --agent-usage-show-skill=git-compose-commit
git-compose-commit --agent-usage-show-skill=ALL --agent-usage-output-dir=./skills
```

## Command-line dispatch

The words MUST, SHOULD, and MAY carry their standards meanings when written
in uppercase. [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119),
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)

The `--agent-usage-*` namespace is reserved for CLIAS options. A CLI MUST
handle these options before normal application initialization and advertise its
CLIAS commands in `--help`. It MUST reject malformed, unknown, duplicate, or
conflicting CLIAS options and combinations with ordinary arguments.

An argument is a CLIAS option only when it occurs in an option position before
`--`. The CLI interprets an ordinary option's value and arguments after `--`
using its normal grammar. A CLIAS invocation MUST match one of the forms below
exactly, so an extra `--` is an error.

CLIAS operations MUST work without application configuration, credentials,
network access, or a particular working directory. Listing and reading MUST
be side-effect-free. Success MUST exit with status zero and put only the
specified output on stdout. Errors MUST exit nonzero and report diagnostics
on stderr. Diagnostics MAY follow platform conventions.

### Legacy extensions

A tool can document a legacy invocation as a tool-specific extension outside
the CLIAS grammar. The standard forms keep their specified arguments and
outputs. For example, `git-compose-commit` accepts `--agent-usage-show-skill=ALL`
as a single argument for its legacy stdout stream. The portable `ALL` command
includes `--agent-usage-output-dir=DIR`.

### Wrapping another CLI

A wrapper that implements CLIAS MUST answer queries from its own catalog. It
MAY include skills from the wrapped command that apply to its interface. To
query the wrapped command's catalog, invoke it directly or use an explicit
pass-through provided by the wrapper.

## Skill catalog

Skill names MUST be unique. A name MUST contain 1–64 ASCII characters in
groups of lowercase letters or digits separated by single hyphens. It MUST
match both the skill's directory name and the `name` in its `SKILL.md` front
matter. Uppercase names are reserved for selectors such as `ALL`.

The producer MUST supply valid Agent Skills documents. Each listed skill MUST
be individually retrievable and included when writing `ALL`. The retrieved
`SKILL.md` MUST be byte-identical to the file written to disk.

Each `SKILL.md` MUST supply a nonempty string at `metadata.version` in its
front matter, for example `metadata: { version: "0.3.0" }`. The producer MUST
ensure that the version it supplies matches this value and MUST change it
whenever the document, supporting files, or their paths change. It MAY use
the executable version or version skills independently. Consumers MUST
compare version identifiers as strings for equality only.

## List skills

`--agent-usage-list-skills` MUST write one ASCII record per skill to stdout in a
stable order. Each record consists of the name, one TAB, and a description.
Descriptions MUST contain only printable ASCII (bytes `0x20` through `0x7E`)
and have at least one non-space character. The description MAY differ from the
one in `SKILL.md`. Aim for about 100 characters that help an agent choose a
skill. An empty catalog MUST produce empty stdout.

Record terminators MUST be LF, CRLF, or CR. Producers SHOULD emit LF. Readers
SHOULD accept all three and treat CRLF as one delimiter.

## Read a skill

`--agent-usage-show-skill=NAME` MUST write exactly the stored `SKILL.md` bytes
to stdout. An unknown name MUST produce an error.

## Synchronize skill directories

`--agent-usage-show-skill=NAME --agent-usage-output-dir=DIR` MUST write
`SKILL.md` and all supporting files under `DIR/NAME/`, preserving their paths
and contents byte for byte. `ALL` selects every skill. With an empty catalog,
`ALL` MUST create an empty directory if `DIR` is absent and leave an existing
destination unchanged. The two options MAY appear in either order. On success,
stdout MUST be empty.

`DIR` is a native platform path. It MAY be absolute or relative to the
working directory and MAY contain bytes that are invalid in UTF-8. Its parent
MUST already exist. The producer MUST create `DIR` if absent or use it if it
is an existing directory. It MUST reject a symlink or reparse point at `DIR`.

The producer MUST create only regular files and directories under `DIR` and
MUST create files without overwriting existing files in place. Skill and
supporting file paths MUST use `/` between components made of ASCII
letters, digits, underscores, dots, or hyphens. The producer MUST reject
absolute paths, empty components, trailing dots (including `.` and `..`), and
Windows device names with or without an extension. It MUST reject duplicate
paths, case-insensitive collisions between path components, and file/directory
conflicts. [Windows filename rules](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)

For each selected skill, the producer MUST apply the following rules in order.

| Existing `DIR/NAME` | Action |
| --- | --- |
| Absent | Install the incoming skill. |
| Missing or invalid manifest, or a different producer | Report a conflict. |
| Contents differ from the installed manifest | Report a conflict. |
| Same version and identical contents | Succeed with the existing directory untouched. |
| Same version and different incoming contents | Report a conflict. |
| Different version and unmodified contents | Replace the whole directory. |

A different version can be an upgrade or a downgrade. Unrelated skill
directories MUST remain untouched. Contents include the relative file paths
and bytes. Added, removed, or renamed files and extra empty directories count
as local changes. Files receive platform-default permissions and metadata.

### Installation manifest

Each installed skill MUST have a regular file named `.clias-install.json` at
its root. This name is reserved and MUST NOT be a supporting-file path or
directory. The manifest is a UTF-8 JSON object with the following fields.

| Field | Value |
| --- | --- |
| `format` | The JSON integer `1`. |
| `producer` | The producer's nonempty, stable identity string. |
| `version` | The installed `metadata.version` string. |
| `files` | An array of objects with `path` and `sha256` strings. |

The producer SHOULD choose an identity in a namespace it controls, such as
`github.com/demerphq/git-compose-commit`. Each file record MUST give the exact
relative path and a SHA-256 digest encoded as 64 lowercase hexadecimal
characters. Record every file, including `SKILL.md`, except the manifest
itself. Paths MUST be unique. JSON objects MUST contain exactly the fields
listed here with no duplicate keys. Producers SHOULD sort the records by
path. Readers MUST accept any record order. In a trusted destination, the
installed manifest is authoritative for the producer, version, and expected
file contents. Synchronization checks the installed `SKILL.md` by digest, as
it does every other recorded file. The manifest is an integrity record for
the installed files and provides no authentication.

### Replacement and recovery

The producer MUST validate every selected skill and stage replacements before
changing any installed skill. It MUST retain the previous directories until
the replacement succeeds. If it encounters a replacement error during the
operation, it MUST attempt to restore the directories it moved and remove new
installations from that attempt. It MUST report a rollback or cleanup failure
and identify any retained recovery files. A cleanup failure after replacement
can leave the new skills installed.

Callers MUST use trusted destination parents and keep other processes from
modifying the tree while synchronization runs. The producer MUST reject
symlinks and reparse points within an existing selected skill. The reference
implementation holds an exclusive `.clias-update` workspace in `DIR` while it
works. An interruption can stop it between directory moves and leave the
catalog partly synchronized. Recovery is manual.

If `.clias-update` remains, confirm that synchronization has stopped and make
a backup of the destination, including the workspace. Its `previous/`
directory can hold earlier versions. An interruption during cleanup can leave
those copies incomplete. Check each copy you plan to keep against the paths
and digests in its manifest. Keep a complete installed copy in place, or move
it aside to restore a verified backup to `DIR/NAME/`. The `new/` directory
can contain incomplete staging files. After recovering the skills you need,
move `.clias-update` outside `DIR` and rerun synchronization.

## Implementations

Rust is the first implementation. The [`clias` crate](rust/) supports Rust 1.77
and later. The host identifies CLIAS options using its own argument parser and
passes the arguments, catalog, and stdout writer to `clias::write_response`.
The host reports returned errors on stderr and chooses the exit status. The
crate checks catalog names, descriptions, and paths. The host supplies valid
Agent Skills documents, their version strings, and their original bytes.

The [conformance fixtures](rust/tests/conformance/) are usable from any language.

## Design and prior art

Skillflag independently addresses the same problem of making bundled Agent
Skills available through a CLI. CLIAS adopted its tab-separated summaries so
agents can choose which document to read from the listing. [Skillflag specification](https://github.com/osolmaz/skillflag/blob/main/docs/SKILLFLAG_SPEC.md)

Skillflag groups its operations under `--skill`, supports an optional
`--skill show` command that can print `SKILL.md`, and exports skill directories
as tar streams. CLIAS uses the longer `--agent-usage-` namespace to reduce
option collisions when retrofitting an existing tool. It requires direct
`SKILL.md` retrieval and lets the CLI synchronize skill directories at a path
the caller chooses. [Skillflag flags and export](https://github.com/osolmaz/skillflag/blob/main/docs/SKILLFLAG_SPEC.md#5-required-cli-flags), [CLIAS prototype](https://github.com/demerphq/git-compose-commit#using-with-coding-agents)

We welcome collaboration with Skillflag and other implementers on
interoperability and lessons from real CLI integrations.

## Adoption

Tools that implement CLIAS MAY link to this specification from their help or
documentation. A link helps users discover the convention and gives other CLI
authors a working example. If you are adding CLIAS to a tool, you can use the
[conformance fixtures](rust/tests/conformance/) to check its behavior.

## Licensing

The specification and project documentation are dedicated to the public
domain under [CC0 1.0](LICENSE).
The reference implementation and conformance fixtures are released under
[the Unlicense](rust/LICENSE).
