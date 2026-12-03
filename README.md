# CLIAS — Command Line Interface Agent Skills

**Draft specification**

CLIAS is a language-independent convention for command-line tools to expose
Agent Skills. An agent can list the skills a tool ships and read the relevant
`SKILL.md` files directly from stdout. The installed executable provides the
instructions for its own version. Skill files follow the
[Agent Skills specification](https://agentskills.io/specification).

```sh
git-compose-commit --agent-usage-list-skills
git-compose-commit --agent-usage-show-skill=git-compose-commit
```

## Query rules

CLIAS reserves `--agent-usage-*` for queries about how to use the executable.
A tool can use its ordinary options to manage skills independently. Its
`--help` should advertise the CLIAS queries it provides.

Each query is a single argument and runs independently of the tool's normal
command processing. Queries must be deterministic and side-effect-free, and
must work without application configuration, credentials, network access, or
a particular working directory. Successful queries exit with status zero and
write only the requested data to stdout. Errors use a nonzero exit status and
diagnostics go to stderr.

Text records and export headers end in LF, CRLF, or CR. Readers must accept all
three and treat CRLF as one delimiter. Paths and file contents in an export are
read by byte count, with their original bytes preserved.

### Wrapping another CLI

A wrapper that implements CLIAS answers standalone queries from its own
catalog. It can include skills from the wrapped command that apply to the
wrapper's interface. To query the wrapped command's catalog, invoke that
command directly or use an explicit pass-through provided by the wrapper.

## Skill names

A skill name matches the `name` in its `SKILL.md` and the directory that
contains it. It is 1–64 ASCII characters long and consists of groups of
lowercase letters or digits separated by single hyphens. Names are
case-sensitive. Uppercase names are reserved for protocol selectors such as
`ALL`.

## List skills

`--agent-usage-list-skills` writes one UTF-8 record per skill in a stable order.
Each record contains the skill name, one tab, and a nonempty description.
Descriptions must fit on one line and contain no tabs. Aim for about 100
characters that tell an agent what the skill does and when to use it. Use the
`SKILL.md` description when it serves that purpose.

## Read a skill

`--agent-usage-show-skill=NAME` writes the complete `SKILL.md` for `NAME`
as stored by the tool. An unknown name is an error.

## Export all skills

`--agent-usage-show-skill=ALL` writes every listed skill's `SKILL.md` and its
supporting files. The first line is `AGENT-USAGE/1`. Each file record contains
the following fields in order.

1. A header line with the path length and content length in decimal bytes,
   separated by a single space. Lengths use ASCII digits and omit leading
   zeroes except for `0` itself.
2. The specified number of path bytes.
3. The specified number of content bytes. The next header starts immediately
   after these bytes.

Records appear in a stable order. A `0 0` header terminates the stream. A
file record has a nonzero path length and may have zero content bytes.
Readers must reject truncated streams or bytes after the terminator.

Paths are relative to the export root. The first component is the skill name,
followed by a file path within that skill. Supporting files can live in
subdirectories. Components are separated by `/` and use ASCII letters, digits,
underscores, dots, or hyphens. Readers must reject empty components, `.` and
`..`, absolute paths, and duplicates. When writing files, readers must also
reject paths that resolve outside the destination or would overwrite an
existing entry.

Per-skill export would let an installer retrieve one skill and its supporting
files. Its option syntax and any additional export formats are open questions.

## Implementations

Rust is the first implementation. The dependency-free [`clias` crate](rust/)
writes all three responses from a catalog of embedded skills. A tool recognizes
the standalone query using its own argument parser, then passes the query,
catalog, and output writer to `clias::write_response`.

## Design and prior art

CLIAS is designed so existing tools can add skill queries with a low risk of
flag collisions. SkillFlag uses `--skill` for discovery and export. CLIAS uses
the `--agent-usage-` prefix so tools can add both queries under a shared
namespace. We adopted SkillFlag's tab-separated summaries so agents can pick
which skill to read from the listing. [SkillFlag specification](https://github.com/osolmaz/skillflag/blob/main/docs/SKILLFLAG_SPEC.md)

SkillFlag exports individual skills as tar archives. CLIAS keeps the
length-prefixed export from the `git-compose-commit` prototype. One stream
carries all the tool's skill files, and a reader needs only the length header,
path, and contents for each record. [Prototype](https://github.com/demerphq/git-compose-commit#using-with-coding-agents)
