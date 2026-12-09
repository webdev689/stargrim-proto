use super::*;

fn files(list: &[&str]) -> Vec<String> {
    list.iter().map(|path| (*path).to_owned()).collect()
}

fn note(path: &str, text: &str) -> Vec<(String, String)> {
    vec![(path.to_owned(), text.to_owned())]
}

#[test]
fn links_name_their_target_before_alias_heading_or_block() {
    let text = "See [[Doors]], [[Doors|the doors]], [[Doors#Locks]] and ![[hinge.png]].";
    let targets: Vec<String> = wikilinks_of(text).into_iter().map(|link| link.target).collect();
    assert_eq!(targets, ["Doors", "Doors", "Doors", "hinge.png"]);
}

#[test]
fn links_in_code_are_not_links() {
    let text = "`[[Not a link]]`\n```\n[[Also not]]\n```\n[[Real]]\n";
    let links = wikilinks_of(text);
    assert_eq!(links, vec![Link { target: "Real".to_owned(), line: 5, split: false }]);
}

#[test]
fn links_resolve_by_name_by_path_and_attachments_by_file_name() {
    let vault = files(&["bible/02-Systems/Doors.md", "bible/Attachments/hinge.png", "bible/Home.md"]);
    let text = "[[Doors]] [[02-Systems/Doors]] ![[hinge.png]] [[Home]]";
    assert!(check(&note("bible/Home.md", text), &vault, |_| None).is_empty());
}

#[test]
fn a_link_to_no_note_is_a_problem() {
    let vault = files(&["bible/Home.md"]);
    let problems = check(&note("bible/Home.md", "line one\n[[Missing]]\n"), &vault, |_| None);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, Some(2));
    assert!(problems[0].message.contains("[[Missing]]"));
}

#[test]
fn code_refs_are_read_from_the_front_matter_only() {
    let text = "---\ntype: system\ncode:\n  - crates/core/src/door.rs#swing\n  - \"crates/core/src/lib.rs\"\nstatus: live\n---\ncode:\n  - not/front/matter.rs\n";
    let refs: Vec<String> = code_refs_of(text).into_iter().map(|link| link.target).collect();
    assert_eq!(refs, ["crates/core/src/door.rs#swing", "crates/core/src/lib.rs"]);
}

#[test]
fn code_refs_must_exist_and_hold_their_symbol() {
    let text = "---\ncode:\n  - crates/core/src/door.rs#swing\n  - crates/core/src/door.rs#lock\n  - crates/core/src/gone.rs\n---\n";
    let read = |path: &str| {
        (path == "crates/core/src/door.rs").then(|| "pub fn swing_speed() {}\npub fn swing() {}".to_owned())
    };
    let problems = check(&note("bible/Home.md", text), &files(&["bible/Home.md"]), read);
    let messages: Vec<&str> = problems.iter().map(|problem| problem.message.as_str()).collect();
    assert_eq!(
        messages,
        ["code: crates/core/src/door.rs defines no \"lock\"", "code: crates/core/src/gone.rs does not exist"]
    );
}

#[test]
fn a_symbol_matches_only_as_a_whole_name() {
    assert!(contains_word("fn swing() {}", "swing"));
    assert!(!contains_word("fn swing_speed() {}", "swing"));
}

#[test]
fn a_link_broken_across_two_lines_is_a_problem_obsidian_resolves_none() {
    let vault = files(&["bible/02-Systems/Doors.md", "bible/Home.md"]);
    let text = "As the [[Doors]] note says ([[Doors Open Before\nthe Player Reaches Them]]), and `[[not code\n`.";
    let problems = check(&note("bible/Home.md", text), &vault, |_| None);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].line, Some(1));
    assert!(problems[0].message.contains("breaks across lines"), "{}", problems[0].message);
}

#[test]
fn a_symbol_is_found_where_each_language_defines_it() {
    let rust = "pub(crate) fn swing() {}\nstruct Shut;\npub const AJAR: u8 = 1;\nenum Lock {\n    Bolted,\n    Keyed(f32),\n}\nstruct Hinge {\n    pub angle: u8,\n}\nmacro_rules! creak { () => {} }\n";
    for symbol in ["swing", "Shut", "AJAR", "Lock", "Bolted", "Keyed", "angle", "creak"] {
        assert!(holds_symbol("crates/core/src/door.rs", rust, symbol), "{symbol}");
    }
    let script = "export async function swing() {}\nexport const AJAR = 1;\nexport interface Shut {\n  readonly angle?: number;\n}\nclass Hinge {\n  private oil(can: (to: number) => void): this {\n    return this;\n  }\n  get wear(): number {\n    return 0;\n  }\n  static fit<T>(\n    door: T,\n  ) {}\n}\n";
    for symbol in ["swing", "AJAR", "Shut", "angle", "oil", "wear", "fit"] {
        assert!(holds_symbol("client/src/door.ts", script, symbol), "{symbol}");
    }
    assert!(holds_symbol("content/door.json", "{ \"swing\": 1 }", "swing"), "a file of no language: named anywhere");
}

#[test]
fn a_symbol_only_imported_called_or_commented_on_is_not_defined() {
    let rust = "use crate::door::{\n    swing,\n    Shut,\n};\n// AJAR is the hinge's.\nfn open() {\n    swing();\n    let angle = Shut::new();\n}\n";
    for symbol in ["swing", "Shut", "AJAR", "new"] {
        assert!(!holds_symbol("crates/core/src/open.rs", rust, symbol), "{symbol}");
    }
    let script = "import {\n  swing,\n  type Shut,\n} from './door.ts';\nimport { AJAR } from './ajar.ts';\nexport { angle } from './angle.ts';\n/** oil is the hinge's. */\ntest('a door', () => {\n  swing(1);\n});\n";
    for symbol in ["swing", "Shut", "AJAR", "angle", "oil", "test"] {
        assert!(!holds_symbol("client/src/open.ts", script, symbol), "{symbol}");
    }
}

#[test]
fn a_rust_name_on_a_line_of_its_own_defines_only_in_a_types_body() {
    let rust = "fn open() {\n    push(\n        swing,\n        angle(1, 2),\n    );\n    let hinge = Hinge {\n        wear: 1,\n    };\n}\n";
    for symbol in ["swing", "angle", "wear"] {
        assert!(!holds_symbol("crates/core/src/open.rs", rust, symbol), "a call's argument or a literal's field");
    }
    let typed = "pub struct Hinge<T>\nwhere\n    T: Copy,\n{\n    pub wear: T,\n}\nenum Lock {\n    Bolted { pins: u8 },\n    Keyed {\n        angle: u8,\n    },\n    Open = 3,\n}\n";
    for symbol in ["wear", "Bolted", "Keyed", "angle", "Open"] {
        assert!(holds_symbol("crates/core/src/door.rs", typed, symbol), "{symbol}");
    }
    let hidden = "const OPEN: &str = \"{ // }\";\nconst SHUT: char = '}';\n/* { */\nfn open() {\n    let raw = r#\"\" }\"#;\n    push(\n        swing,\n    );\n}\nstruct Hinge {\n    angle: u8,\n}\n";
    assert!(!holds_symbol("crates/core/src/open.rs", hidden, "swing"), "braces in literals and comments open nothing");
    assert!(holds_symbol("crates/core/src/open.rs", hidden, "angle"), "nor shut the body after them");
}

#[test]
fn a_note_line_past_the_width_is_refused_but_front_matter_code_and_tables_are_not() {
    let long = "word ".repeat(30);
    let text = format!("---\ntags: [{long}]\n---\n{long}\n```\n{long}\n```\n| {long} |\n- {long}\n# {long}\n");
    let lines: Vec<usize> = wide_lines(&text).into_iter().map(|(line, _)| line).collect();
    assert_eq!(lines, vec![4, 9]);
    let problems = check(&note("bible/Doors.md", &text), &files(&["bible/Doors.md"]), |_| None);
    assert_eq!(problems.len(), 2);
    assert!(problems[0].message.contains("150-character"), "{}", problems[0].message);
}
