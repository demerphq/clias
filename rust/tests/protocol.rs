use clias::{write_response, Skill, SupportingFile};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const DOCUMENT: &[u8] = include_bytes!("conformance/catalog/example/SKILL.md");
const BINARY: &[u8] = include_bytes!("conformance/catalog/example/data/input.bin");
const SKILL: Skill<'_> = Skill {
    name: "example",
    description: "Read files.",
    document: DOCUMENT,
    files: &[SupportingFile {
        path: "data/input.bin",
        contents: BINARY,
    }],
};
const SECOND: Skill<'_> = Skill {
    name: "other",
    description: "Write files.",
    document: include_bytes!("conformance/catalog/other/SKILL.md"),
    files: &[],
};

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
    write_response(&["--agent-usage-list-skills"], &catalog, &mut response).unwrap();
    assert_eq!(response, include_bytes!("conformance/listing.tsv"));

    for skill in &catalog {
        response.clear();
        let query = format!("--agent-usage-show-skill={}", skill.name);
        write_response(&[query], &catalog, &mut response).unwrap();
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
            write_response(&args, &[SKILL, SECOND], &mut response).is_err(),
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
    write_response(&["--agent-usage-list-skills"], &[], &mut response).unwrap();
    let args = [
        "--agent-usage-show-skill=ALL".into(),
        output_arg(&destination),
    ];
    write_response(&args, &[], &mut response).unwrap();
    assert!(response.is_empty());
    assert_eq!(fs::read_dir(destination).unwrap().count(), 0);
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
            write_response(&args, &[Skill { name, ..SKILL }], Vec::new()).is_err(),
            "{name}"
        );
    }
    assert!(write_response(&args, &[SKILL, SKILL], Vec::new()).is_err());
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
        assert!(write_response(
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
    ] {
        let files = [SupportingFile {
            path,
            contents: BINARY,
        }];
        assert!(
            write_response(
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
            write_response(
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
fn writes_one_or_all_skills_without_overwriting() {
    let temp = TempDir::new();
    let catalog = [SKILL, SECOND];
    for (selector, all) in [("example", false), ("ALL", true)] {
        let destination = temp.0.join(selector);
        let args = [
            output_arg(&destination),
            format!("--agent-usage-show-skill={selector}").into(),
        ];
        let mut response = Vec::new();
        write_response(&args, &catalog, &mut response).unwrap();
        assert!(response.is_empty());
        let document = destination.join("example/SKILL.md");
        assert_eq!(fs::read(&document).unwrap(), DOCUMENT);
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

        fs::write(&document, b"keep these contents").unwrap();
        let error = write_response(&args, &catalog, &mut response).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&document).unwrap(), b"keep these contents");
    }
}

#[test]
fn concurrent_writers_share_the_exclusive_destination_rule() {
    let temp = TempDir::new();
    let destination = temp.0.join("shared");
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    let results = std::thread::scope(|scope| {
        let write = || write_response(&args, &[SKILL], Vec::new());
        let first = scope.spawn(write);
        let second = scope.spawn(write);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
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
    assert!(write_response(&args, &[SKILL], Vec::new()).is_err());
    assert!(!target.exists());
    assert_eq!(fs::read_link(destination).unwrap(), target);
}

#[test]
fn removes_destination_after_partial_failure() {
    let temp = TempDir::new();
    let destination = temp.0.join("partial");
    let too_long = "x".repeat(32_768);
    let skill = Skill {
        files: &[SupportingFile {
            path: &too_long,
            contents: BINARY,
        }],
        ..SKILL
    };
    let args = [
        "--agent-usage-show-skill=example".into(),
        output_arg(&destination),
    ];
    let error = write_response(&args, &[skill], Vec::new()).unwrap_err();
    assert!(error.to_string().contains("could not write skills"));
    assert!(!destination.exists());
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
    write_response(&args, &[SKILL], Vec::new()).unwrap();
    assert_eq!(
        fs::read(destination.join("example/SKILL.md")).unwrap(),
        DOCUMENT
    );
}
