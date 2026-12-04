# CLIAS — Command Line Interface Agent Skills

**Specification draft 0.2**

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

## Write skill directories

`--agent-usage-show-skill=NAME --agent-usage-output-dir=DIR` MUST write
`SKILL.md` and all supporting files under `DIR/NAME/`, preserving their paths
and contents byte for byte. `ALL` selects every skill. With an empty catalog,
`ALL` MUST create an empty `DIR`. The two options MAY appear in either order.
On success, stdout MUST be empty.

`DIR` is a native platform path. It MAY be absolute or relative to the
working directory and MAY contain bytes that are invalid in UTF-8. Its parent
MUST already exist. The producer MUST create `DIR` exclusively and reject any
existing entry there, including a symlink or reparse point. If a write fails
after creation, the producer MUST attempt to remove the directory it created
and report any cleanup failure.

The producer MUST create only regular files and directories under `DIR` and
MUST create files without overwriting existing entries. Skill and supporting
file paths MUST use `/` between components. Components MUST contain only ASCII
letters, digits, underscores, dots, or hyphens. The producer MUST reject
absolute paths, empty components, trailing dots (including `.` and `..`), and
Windows device names with or without an extension. It MUST reject duplicate
paths, case-insensitive collisions between path components, and file/directory
conflicts. [Windows filename rules](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)

Materialized files receive platform-default permissions and metadata. The
caller sets executable permissions where needed and handles merging,
replacing, and upgrading installed skills. Safe materialization assumes a
trusted parent directory and a destination tree that other processes leave
alone until the operation finishes. Interruption can leave a partial directory
behind.

## Implementations

Rust is the first implementation. The dependency-free [`clias` crate](rust/)
supports Rust 1.77 and later. The host identifies CLIAS options using its own
argument parser and passes the arguments, catalog, and stdout writer to
`clias::write_response`. The host reports returned errors on stderr and
chooses the exit status. The crate checks catalog names, descriptions, and
paths. The host supplies valid Agent Skills documents and their original bytes.

The [conformance fixtures](rust/tests/conformance/) are usable from any language.

## Design and prior art

CLIAS is designed so existing tools can add skill queries with a low risk of
flag collisions. SkillFlag uses `--skill` for discovery and export. CLIAS uses
the `--agent-usage-` prefix so tools can add both queries under a shared
namespace. We adopted SkillFlag's tab-separated summaries so agents can pick
which skill to read from the listing. [SkillFlag specification](https://github.com/osolmaz/skillflag/blob/main/docs/SKILLFLAG_SPEC.md)

SkillFlag exports individual skills as tar archives. A CLIAS caller can read
instructions directly or ask the tool to write the skill directories where
they are needed. The CLIAS options grew out of the `git-compose-commit`
prototype. [Prototype](https://github.com/demerphq/git-compose-commit#using-with-coding-agents)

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
