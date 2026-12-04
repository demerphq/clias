use clias::{write_response, Skill, SupportingFile};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const DOCUMENT: &[u8] = b"---\r\nname: example\r\ndescription: Read files.\r\n---\r\n";
const BINARY: &[u8] = b"\x00\r\n\xFF";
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
    document: b"---\nname: other\ndescription: Write files.\n---\n",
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
    let catalog = [SKILL];
    let mut response = Vec::new();
    write_response(&["--agent-usage-list-skills"], &catalog, &mut response).unwrap();
    assert_eq!(response, b"example\tRead files.\n");

    response.clear();
    write_response(
        &["--agent-usage-show-skill=example"],
        &catalog,
        &mut response,
    )
    .unwrap();
    assert_eq!(response, DOCUMENT);
}

#[test]
fn invalid_catalog_writes_nothing() {
    let temp = TempDir::new();
    let destination = temp.0.join("invalid");
    let args = [
        "--agent-usage-show-skill=ALL".into(),
        output_arg(&destination),
    ];
    for skill in [
        Skill {
            name: "ALL",
            ..SKILL
        },
        Skill {
            description: "Injected\tcolumn",
            ..SKILL
        },
        Skill {
            files: &[SupportingFile {
                path: "../other",
                contents: BINARY,
            }],
            ..SKILL
        },
    ] {
        let mut response = Vec::new();
        assert!(write_response(&args, &[skill], &mut response).is_err());
        assert!(response.is_empty());
        assert!(!destination.exists());
    }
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

        fs::write(&document, b"keep these contents").unwrap();
        let error = write_response(&args, &catalog, &mut response).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&document).unwrap(), b"keep these contents");
    }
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

#[cfg(unix)]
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
