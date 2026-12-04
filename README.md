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
git-compose-commit --agent-usage-show-skill=ALL --agent-usage-output-dir=./skills
```

## Query rules

CLIAS reserves `--agent-usage-*` for queries about how to use the executable.
A tool can use its ordinary options to manage skills independently. Its
`--help` should advertise the CLIAS queries it provides.

CLIAS operations run independently of normal command processing and reject
ordinary command arguments. They must work without application configuration,
credentials, network access, or a particular working directory. List and read
operations are side-effect-free. Successful operations exit with status zero.
Stdout carries only the output defined for the operation. Errors use a nonzero
exit status and diagnostics go to stderr.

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

`--agent-usage-list-skills` writes one UTF-8 record per skill to stdout in a
stable order. Each record contains the skill name, one tab, and a nonempty
description. Records end in LF, CRLF, or CR. Readers must accept all three and
treat CRLF as one delimiter.
Descriptions must fit on one line and contain no tabs. Aim for about 100
characters that tell an agent what the skill does and when to use it. Use the
`SKILL.md` description when it serves that purpose.

## Read a skill

`--agent-usage-show-skill=NAME` writes the complete `SKILL.md` for `NAME` to
stdout as stored by the tool. An unknown name is an error.

## Write skill directories

`--agent-usage-show-skill=NAME --agent-usage-output-dir=DIR` writes the named
skill's `SKILL.md` and supporting files under `DIR/NAME/`, preserving their
paths and bytes. Use `ALL` in place of `NAME` to write every listed skill. The
two options may appear in either order. A successful write leaves stdout empty.

`DIR` may be absolute or relative to the current working directory. Its parent
must exist. The tool must create `DIR` exclusively and fail if it already
exists. If a write fails after creating `DIR`, the tool must attempt to remove
the directory it created and report any cleanup failure.

The tool writes regular files and directories within `DIR`. Supporting file
paths are relative to the skill directory. Each component uses ASCII letters,
digits, underscores, dots, or hyphens. The tool must reject empty components,
`.` and `..`, absolute paths, and duplicate paths. It must create files without
overwriting existing entries.

## Implementations

Rust is the first implementation. The dependency-free [`clias` crate](rust/)
serves all three operations from a catalog of embedded skills. A tool uses
its own argument parser to identify CLIAS options, then passes the arguments,
catalog, and output writer to `clias::write_response`.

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
