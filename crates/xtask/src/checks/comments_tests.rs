use super::*;

fn problems_in(path: &str, text: &str) -> Vec<Problem> {
    check(&[(path.to_owned(), text.to_owned())])
}

#[test]
fn consecutive_line_comments_form_one_comment() {
    let text = "// one\n// two\nfn open() {}\n// three\n";
    let comments = rust_comments(text);
    assert_eq!(comments.len(), 2);
    assert_eq!(comments[0].lines, vec![(1, " one".to_owned()), (2, " two".to_owned())]);
    assert_eq!(comments[1].lines, vec![(4, " three".to_owned())]);
}

#[test]
fn a_trailing_comment_stands_alone() {
    let text = "// above\nlet speed = 3; // beside\n// below\n";
    assert_eq!(rust_comments(text).len(), 3);
}

#[test]
fn strings_raw_strings_and_characters_are_not_comments() {
    let text = r##"let url = "https://example.com"; let raw = r#"a // b "quoted""#; let slash = '/'; let tick = '\''; let life: &'static str = "";
// real
"##;
    let comments = rust_comments(text);
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].lines[0].0, 2);
}

#[test]
fn block_comments_nest_and_keep_their_lines() {
    let text = "/* outer /* inner */ still outer\n second line */\nfn open() {}\n";
    let comments = rust_comments(text);
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].lines.len(), 2);
    assert_eq!(comments[0].lines[1].0, 2);
}

#[test]
fn eight_lines_pass_and_nine_do_not() {
    let eight = "/// why\n".repeat(MAX_COMMENT_LINES);
    assert!(problems_in("crates/core/src/lib.rs", &eight).is_empty());
    let nine = "/// why\n".repeat(MAX_COMMENT_LINES + 1);
    let problems = problems_in("crates/core/src/lib.rs", &nine);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, Some(1));
}

#[test]
fn a_doc_example_does_not_count_toward_the_limit() {
    let text = format!("/// why\n/// ```\n{}/// ```\n", "/// let speed = 2;\n".repeat(20));
    assert!(problems_in("crates/core/src/lib.rs", &text).is_empty());
}

#[test]
fn an_unclosed_example_counts_toward_the_limit() {
    let text = format!("/// why\n/// ```\n{}", "/// let speed = 2;\n".repeat(MAX_COMMENT_LINES));
    let problems = problems_in("crates/core/src/lib.rs", &text);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].message.contains("9-line comment"));
}

#[test]
fn history_inside_an_example_is_still_a_problem() {
    let text = "/// why\n/// ```\n/// let fixed = 1; // see #1674\n/// ```\n";
    let problems = problems_in("crates/core/src/lib.rs", text);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, Some(3));
}

#[test]
fn a_comment_that_links_or_names_a_note_is_a_problem() {
    let cases = [
        "// as [[Doors]] says, the door opens\n",
        "/// The lamps dim (`Lamps.md` \"Dusk\")\n",
        "// see Comments Say Why.md\n",
        "// The door swings at 0.5 rad; see the Doors note.\n",
        "/// as its entry in the Code Map note.\n",
        "// what is fitted to it is in the bible's Rooms note\n",
        "// as Hand-off.md says\n",
        "// Lessons from Elsewhere.md\n",
    ];
    for case in cases {
        assert_eq!(problems_in("crates/core/src/lib.rs", case).len(), 1, "{case}");
    }
}

#[test]
fn a_wiki_link_in_inline_code_or_a_shouting_file_is_no_note() {
    let cases = [
        "/// Links read as `[[Note]]` and `[[Note|shown]]`\n",
        "// as README.md and CLAUDE.md say\n",
        "/// One note: when, on which channel, its key\n",
        "// Each note is built from the FM bank, and the note wraps where the room is narrow\n",
        "/** Whether `note` was merged since the player last pressed Play. */\n",
        "/// \"borders\": [[a, b]], \"path\": [[x, y]]\n",
    ];
    for case in cases {
        assert!(problems_in("crates/core/src/lib.rs", case).is_empty(), "{case}");
    }
}

#[test]
fn history_in_a_comment_is_a_problem() {
    let cases = [
        "// changed on 2026-11-14 for the patch\n",
        "// see #1674 for the reason\n",
        "// HOST-SPLIT: keeps the host small\n",
        "// WG2-EDIT keeps the layer\n",
        "// explained in bible/03-Code/Lamps.md\n",
        "// see PR#1674 for the reason\n",
        "// GH-1674, as JIRA-2210 asked\n",
        "// NAV-12 keeps the door\n",
        "// changed on 17 Nov 2026\n",
        "// changed on 3 September 2026\n",
        "// changed on 2026/11/14\n",
        "// changed on November 17, 2026\n",
        "// fixed in PR 1674\n",
        "// changed 26/11/2026\n",
        "// changed 3/9/2026\n",
        "// fixed in PR227\n",
        "// as pull request 227 asked\n",
    ];
    for case in cases {
        assert_eq!(problems_in("crates/core/src/lib.rs", case).len(), 1, "{case}");
    }
}

#[test]
fn ordinary_words_are_not_history() {
    let cases = [
        "// UTF-8 text, SHA-256 prints, a 2D grid, item #1 of a list\n",
        "// The door swings at 0.5 rad and 20 Hz, at dusk.\n",
        "// x-axis and y-axis meet at the hinge.\n",
        "// ISO-8601 times, RFC-3339 stamps, May 2026's dusk, 3 maybe 2026 doors\n",
        "// the GPU may issue 64 draws a frame\n",
        "// CRC-32 sums, AES-256 keys, HTTP-2 frames and TLS-13\n",
        "// the ink #303030, the sky #30a0ff, a glint #fe9 and #fe9a, a shade #30303080\n",
    ];
    for case in cases {
        assert!(problems_in("crates/core/src/lib.rs", case).is_empty(), "{case}");
    }
}

#[test]
fn a_comment_line_past_the_width_is_refused_unless_it_cannot_wrap() {
    let words = "word ".repeat(30);
    assert_eq!(overlong(&format!("    // {words}")), Some(157));
    assert_eq!(overlong(&format!("// {}", "w".repeat(117))), None, "120 is allowed");
    assert_eq!(overlong(&format!("// see https://{}", "u".repeat(120))), None, "a URL");
    assert_eq!(overlong(&format!("/// `{}`", "c ".repeat(70))), None, "one code span, the line's only word");
    assert_eq!(overlong(&format!("- [[{}]]", "Note ".repeat(30))), None, "one wiki link");
    let problems = problems_in("crates/core/src/door.rs", &format!("// {words}\nfn open() {{}}\n"));
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, Some(1));
    assert!(problems[0].message.contains("153-character"), "{}", problems[0].message);
}

#[test]
fn a_wide_line_inside_a_comment_s_example_is_left() {
    let text = format!("/// ```\n/// let x = \"{}\";\n/// ```\nfn open() {{}}\n", "y".repeat(120));
    assert!(problems_in("crates/core/src/door.rs", &text).is_empty());
}
