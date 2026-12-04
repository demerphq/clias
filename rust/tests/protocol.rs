use clias::{write_response, Catalog, Skill, SupportingFile};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const DOCUMENT: &[u8] = include_bytes!("conformance/catalog/example/SKILL.md");
const BINARY: &[u8] = include_bytes!("conformance/catalog/example/data/input.bin");
const PRODUCER: &str = "example.test/clias";
const MANIFEST: &str = "example/.clias-install.json";
const SKILL: Skill<'_> = Skill {
    name: "example",
    version: "initial",
    description: "Read files.",
    document: DOCUMENT,
    files: &[SupportingFile {
        path: "data/input.bin",
        contents: BINARY,
    }],
};
const SECOND: Skill<'_> = Skill {
    name: "other",
    version: "unchanged",
    description: "Write files.",
    document: include_bytes!("conformance/catalog/other/SKILL.md"),
    files: &[],
};
const REVISION: Skill<'_> = Skill {
    version: "revised",
    document: include_bytes!("conformance/update/example/SKILL.md"),
    files: &[SupportingFile {
        path: "references/note.txt",
        contents: include_bytes!("conformance/update/example/references/note.txt"),
    }],
    ..SKILL
};

fn respond(
    args: &[impl AsRef<std::ffi::OsStr>],
    skills: &[Skill<'_>],
    out: impl Write,
) -> io::Result<()> {
    write_response(
        args,
        &Catalog {
            producer: PRODUCER,
            skills,
        },
        out,
    )
}

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("clias-test-{}-{id}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn output_arg(path: &Path) -> OsString {
    let mut option = OsString::from("--agent-usage-output-dir=");
    option.push(path);
    option
}

#[test]
fn list_and_read() {
    let catalog = [SKILL, SECOND];
    let mut response = Vec::new();
    respond(&["--agent-usage-list-skills"], &catalog, &mut response).unwrap();
    assert_eq!(response, include_bytes!("conformance/listing.tsv"));

    for skill in &catalog {
        response.clear();
        let query = format!("--agent-usage-show-skill={}", skill.name);
        respond(&[query], &catalog, &mut response).unwrap();
        assert_eq!(response, skill.document);
    }
}

#[test]
fn rejects_malformed_invocations() {
    let temp = TempDir::new();
    let destination = temp.0.join("invalid output");
    for line in include_str!("conformance/invalid-options.tsv").lines() {
        let args: Vec<_> = line
            .split('\t')
            .map(|arg| arg.replace("<DIR>", &destination.to_string_lossy()))
            .collect();
        let mut response = Vec::new();
        assert!(
            respond(&args, &[SKILL, SECOND], &mut response).is_err(),
            "{line}"
        );
        assert!(response.is_empty(), "{line}");
        assert!(!destination.exists(), "{line}");
    }
}

#[test]
fn an_empty_catalog_lists_and_writes_nothing() {
    let temp = TempDir::new();
    let destination = temp.0.join("empty");
    let mut response = Vec::new();
    respond(&["--agent-usage-list-skills"], &[], &mut response).unwrap();
    let args = [
        "--agent-usage-show-skill=ALL".into(),
        output_arg(&destination),
    ];
    respond(&args, &[], &mut response).unwrap();
    assert!(response.is_empty());
    assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
    fs::write(destination.join("keep"), b"unrelated").unwrap();
    respond(&args, &[], &mut response).unwrap();
    assert_eq!(fs::read(destination.join("keep")).unwrap(), b"unrelated");
}

#[test]
fn invalid_catalog_writes_nothing() {
    let temp = TempDir::new();
    let destination = temp.0.join("invalid");
    let args = [
        "--agent-usage-show-skill=ALL".into(),
        output_arg(&destination),
    ];
    for name in ["ALL", "example--other", "example_", "com9", "é"] {
        assert!(
            respond(&args, &[Skill { name, ..SKILL }], Vec::new()).is_err(),
            "{name}"
        );
    }
    assert!(respond(&args, &[SKILL, SKILL], Vec::new()).is_err());
    assert!(respond(
        &args,
        &[Skill {
            version: "",
            ..SKILL
        }],
        Vec::new()
    )
    .is_err());
    for description in [
        "",
        "   ",
        "café",
        "Link\ttext",
        "Text\r",
        "Text\n",
        "Text\x7f",
        "Text\0",
    ] {
        assert!(respond(
            &args,
            &[Skill {
                description,
                ..SKILL
            }],
            Vec::new()
        )
        .is_err());
    }
    for path in [
        "../other",
        "/absolute",
        "refs//example",
        "refs/source.",
        "LPT3.txt",
        "skill.md",
        ".CLIAS-INSTALL.JSON",
        ".clias-install.json/child",
    ] {
        let files = [SupportingFile {
            path,
            contents: BINARY,
        }];
        assert!(
            respond(
                &args,
                &[Skill {
                    files: &files,
                    ..SKILL
                }],
                Vec::new()
            )
            .is_err(),
            "{path}"
        );
    }
    for paths in [
        ["ref", "ref/a"],
        ["ref/a", "ref"],
        ["Data/file", "data/other"],
        ["ref/a", "ref/a"],
    ] {
        let files = paths.map(|path| SupportingFile {
            path,
            contents: BINARY,
        });
        assert!(
            respond(
                &args,
                &[Skill {
                    files: &files,
                    ..SKILL
                }],
                Vec::new()
            )
            .is_err(),
            "{paths:?}"
        );
    }
    assert!(!destination.exists());
}

#[test]
fn installs_and_repeats_one_or_all_skills() {
    let temp = TempDir::new();
    let catalog = [SKILL, SECOND];
    for (selector, all) in [("example", false), ("ALL", true)] {
        let destination = temp.0.join(selector);
        let args = [
            output_arg(&destination),
            format!("--agent-usage-show-skill={selector}").into(),
        ];
        let mut response = Vec::new();
        respond(&args, &catalog, &mut response).unwrap();
        assert!(response.is_empty());
        let document = destination.join("example/SKILL.md");
        assert_eq!(fs::read(&document).unwrap(), DOCUMENT);
        let actual: serde_json::Value =
            serde_json::from_slice(&fs::read(destination.join(MANIFEST)).unwrap()).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("conformance/manifest-example.json")).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(
            fs::read(destination.join("example/data/input.bin")).unwrap(),
            BINARY
        );
        assert_eq!(destination.join("other/SKILL.md").exists(), all);
        if all {
            assert_eq!(
                fs::read(destination.join("other/SKILL.md")).unwrap(),
                SECOND.document
            );
        }

        let old_time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000);
        for path in [&document, &destination.join(MANIFEST)] {
            let file = fs::OpenOptions::new().write(true).open(path).unwrap();
            file.set_modified(old_time).unwrap();
        }
        respond(&args, &catalog, &mut response).unwrap();
        for path in [&document, &destination.join(MANIFEST)] {
            assert_eq!(fs::metadata(path).unwrap().modified().unwrap(), old_time);
        }
        assert!(response.is_empty());
    }
}

#[test]
fn synchronizes_in_both_directions_and_removes_obsolete_files() {
    let temp = TempDir::new();
    let destination = temp.0.join("catalog");
    let args = [
        "--agent-usage-show-skill=ALL".into(),
        output_arg(&destination),
    ];
    respond(&args, &[SKILL, SECOND], Vec::new()).unwrap();
    let sibling = destination.join("other/SKILL.md");
    let unchanged = fs::read(&sibling).unwrap();
    let unrelated = destination.join("manual-installation");
    fs::create_dir(&unrelated).unwrap();
    fs::write(unrelated.join("notes"), b"keep").unwrap();

    respond(&args, &[REVISION], Vec::new()).unwrap();
    assert!(!destination.join("example/data").exists());
    assert_eq!(
        fs::read(destination.join("example/SKILL.md")).unwrap(),
        REVISION.document
    );
    assert_eq!(
        fs::read(destination.join("example/references/note.txt")).unwrap(),
        REVISION.files[0].contents
    );

    respond(&args, &[SKILL], Vec::new()).unwrap();
    assert!(!destination.join("example/references").exists());
    assert_eq!(
        fs::read(destination.join("example/SKILL.md")).unwrap(),
        DOCUMENT
    );
    assert_eq!(
        fs::read(destination.join("example/data/input.bin")).unwrap(),
        BINARY
    );
    assert_eq!(fs::read(sibling).unwrap(), unchanged);
    assert_eq!(fs::read(unrelated.join("notes")).unwrap(), b"keep");
}

#[test]
fn a_leftover_workspace_preserves_recovery_files() {
    let temp = TempDir::new();
    let destination = temp.0.join("catalog");
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    respond(&args, &[SKILL], Vec::new()).unwrap();

    let workspace = destination.join(".clias-update");
    let previous = workspace.join("previous");
    let backup = previous.join("example");
    let installed = destination.join("example");
    fs::create_dir_all(&previous).unwrap();
    fs::rename(&installed, &backup).unwrap();

    let error = respond(&args, &[REVISION], Vec::new()).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(backup.join("SKILL.md")).unwrap(), DOCUMENT);
    assert!(!installed.exists());

    fs::rename(&backup, &installed).unwrap();
    fs::rename(&workspace, temp.0.join("recovery-copy")).unwrap();
    respond(&args, &[REVISION], Vec::new()).unwrap();
    assert_eq!(
        fs::read(installed.join("SKILL.md")).unwrap(),
        REVISION.document
    );
}

#[test]
fn refuses_unmanaged_or_foreign_skills_and_same_version_conflicts() {
    let temp = TempDir::new();
    let destination = temp.0.join("catalog");
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    respond(&args, &[SKILL], Vec::new()).unwrap();
    let manifest = destination.join(MANIFEST);
    let before = fs::read(&manifest).unwrap();

    let foreign = Catalog {
        producer: "other.test/clias",
        skills: &[REVISION],
    };
    assert!(write_response(&args, &foreign, Vec::new()).is_err());
    let modified = [DOCUMENT, b"\nExtra instructions.\n"].concat();
    let same_version = Skill {
        document: &modified,
        ..SKILL
    };
    assert!(respond(&args, &[same_version], Vec::new()).is_err());
    assert_eq!(fs::read(&manifest).unwrap(), before);

    fs::write(&manifest, b"{\"format\":1}").unwrap();
    assert!(respond(&args, &[REVISION], Vec::new()).is_err());
    assert_eq!(fs::read(&manifest).unwrap(), b"{\"format\":1}");
    fs::remove_file(&manifest).unwrap();
    assert!(respond(&args, &[REVISION], Vec::new()).is_err());
    assert!(!manifest.exists());
    assert_eq!(
        fs::read(destination.join("example/SKILL.md")).unwrap(),
        DOCUMENT
    );
}

#[test]
fn local_changes_prevent_all_replacements() {
    let temp = TempDir::new();
    const OTHER_REVISION: Skill<'_> = Skill {
        version: "revised",
        document:
            b"---\nname: other\ndescription: Write files.\nmetadata: { version: revised }\n---\n",
        ..SECOND
    };
    for (index, change) in ["edited", "added", "removed"].into_iter().enumerate() {
        let destination = temp.0.join(index.to_string());
        let args = [
            "--agent-usage-show-skill=ALL".into(),
            output_arg(&destination),
        ];
        respond(&args, &[SKILL, SECOND], Vec::new()).unwrap();
        let data = destination.join("example/data/input.bin");
        match change {
            "edited" => fs::write(&data, b"keep the local edit").unwrap(),
            "added" => fs::write(
                destination.join("example/notes"),
                b"keep the local addition",
            )
            .unwrap(),
            "removed" => fs::remove_file(&data).unwrap(),
            _ => unreachable!(),
        }

        assert!(respond(&args, &[OTHER_REVISION, REVISION], Vec::new()).is_err());
        assert_eq!(
            fs::read(destination.join("other/SKILL.md")).unwrap(),
            SECOND.document
        );
        assert!(!destination.join(".clias-update").exists());
        match change {
            "edited" => assert_eq!(fs::read(&data).unwrap(), b"keep the local edit"),
            "added" => assert_eq!(
                fs::read(destination.join("example/notes")).unwrap(),
                b"keep the local addition"
            ),
            "removed" => assert!(!data.exists()),
            _ => unreachable!(),
        }
    }
}

#[test]
fn concurrent_writers_leave_one_complete_installation() {
    let temp = TempDir::new();
    let destination = temp.0.join("shared");
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    let results = std::thread::scope(|scope| {
        let write = || respond(&args, &[SKILL], Vec::new());
        let first = scope.spawn(write);
        let second = scope.spawn(write);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert!(results.iter().any(|result| result.is_ok()));
    assert!(results
        .iter()
        .filter_map(|result| result.as_ref().err())
        .all(|error| error.kind() == io::ErrorKind::AlreadyExists));
    assert_eq!(
        fs::read(destination.join("example/SKILL.md")).unwrap(),
        DOCUMENT
    );
}

#[cfg(unix)]
#[test]
fn rejects_a_symlink_as_the_destination() {
    let temp = TempDir::new();
    let target = temp.0.join("missing");
    let destination = temp.0.join("link");
    std::os::unix::fs::symlink(&target, &destination).unwrap();
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    assert!(respond(&args, &[SKILL], Vec::new()).is_err());
    assert!(!target.exists());
    assert_eq!(fs::read_link(destination).unwrap(), target);
}

#[cfg(unix)]
#[test]
fn refuses_to_replace_an_installed_skill_containing_a_symlink() {
    let temp = TempDir::new();
    let target = temp.0.join("external-data");
    let destination = temp.0.join("catalog");
    let data = destination.join("example/data/input.bin");
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    respond(&args, &[SKILL], Vec::new()).unwrap();
    fs::rename(&data, &target).unwrap();
    std::os::unix::fs::symlink(&target, &data).unwrap();

    assert!(respond(&args, &[REVISION], Vec::new()).is_err());
    assert_eq!(fs::read_link(&data).unwrap(), target);
    assert_eq!(fs::read(&target).unwrap(), BINARY);
}

#[test]
fn a_staging_failure_leaves_the_previous_installation_intact() {
    let temp = TempDir::new();
    let destination = temp.0.join("partial");
    let too_long = "x".repeat(32_768);
    let skill = Skill {
        files: &[SupportingFile {
            path: &too_long,
            contents: BINARY,
        }],
        ..REVISION
    };
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    assert!(respond(&args, std::slice::from_ref(&skill), Vec::new()).is_err());
    assert!(!destination.exists());

    respond(&args, &[SKILL], Vec::new()).unwrap();
    assert!(respond(&args, &[skill], Vec::new()).is_err());
    assert_eq!(
        fs::read(destination.join("example/SKILL.md")).unwrap(),
        DOCUMENT
    );
    assert_eq!(
        fs::read(destination.join("example/data/input.bin")).unwrap(),
        BINARY
    );
    assert!(!destination.join(".clias-update").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn accepts_a_native_path_with_non_unicode_bytes() {
    use std::os::unix::ffi::OsStrExt;

    let temp = TempDir::new();
    let destination = temp.0.join(std::ffi::OsStr::from_bytes(b"skills-\xff"));
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    respond(&args, &[SKILL], Vec::new()).unwrap();
    assert_eq!(
        fs::read(destination.join("example/SKILL.md")).unwrap(),
        DOCUMENT
    );
}
