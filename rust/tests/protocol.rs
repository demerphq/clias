use clias::{write_response, Skill, SupportingFile};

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

#[test]
fn list_read_and_export() {
    let catalog = [SKILL];
    let mut response = Vec::new();
    write_response("--agent-usage-list-skills", &catalog, &mut response).unwrap();
    assert_eq!(response, b"example\tRead files.\n");

    response.clear();
    write_response("--agent-usage-show-skill=example", &catalog, &mut response).unwrap();
    assert_eq!(response, DOCUMENT);

    response.clear();
    write_response("--agent-usage-show-skill=ALL", &catalog, &mut response).unwrap();
    let mut expected =
        format!("AGENT-USAGE/1\n16 {}\nexample/SKILL.md", DOCUMENT.len()).into_bytes();
    expected.extend(DOCUMENT);
    expected.extend(b"22 4\nexample/data/input.bin");
    expected.extend(BINARY);
    expected.extend(b"0 0\n");
    assert_eq!(response, expected);
}

#[test]
fn invalid_catalog_writes_nothing() {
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
        assert!(write_response("--agent-usage-show-skill=ALL", &[skill], &mut response).is_err());
        assert!(response.is_empty());
    }
}
