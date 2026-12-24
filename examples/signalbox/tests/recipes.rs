use recursa::{Parsed, Pretty};
use recursa_example_signalbox::grammar::{Script, Statement};
use recursa_example_signalbox::{evaluate, format, names, parse, rename};

const SCRIPT: &str = include_str!("../morning.box");

fn value(source: &str) -> Option<i64> {
    let source = format!("let x = {source};");
    let script = parse(&source).expect("parses").into_ast();
    let Some(Statement::Let(statement)) = script.statements.first() else {
        panic!("a let statement");
    };
    evaluate(&statement.value)
}

#[test]
fn operators_follow_the_precedence_table() {
    assert_eq!(value("40 + 2 * 10"), Some(60));
    assert_eq!(value("(40 + 2) * 10"), Some(420));
    assert_eq!(value("10 - 3 - 2"), Some(5));
    assert_eq!(value("-2 * 3 + 1"), Some(-5));
}

#[test]
fn errors_say_where_and_what() {
    for (source, message) in [
        ("signal Crewe;", "1:13: expected `at`"),
        (
            "let x = 1;\nlet y = ;",
            "2:9: expected `(` or `-` or a name or a number",
        ),
        ("let ? = 1;", "1:5: I can't read this"),
        (
            "signal Crewe at 40 show steady, bell, flashing;",
            "1:39: a signal can't be steady and flashing at once",
        ),
    ] {
        assert_eq!(parse(source).err().as_deref(), Some(message));
    }
}

#[test]
fn formatting_keeps_comments_and_breaks_long_lists() {
    let expected = include_str!("../morning.formatted.box");
    assert_eq!(format(SCRIPT).as_deref(), Ok(expected));
}

#[test]
fn optional_words_are_dropped_or_recorded() {
    let script = parse(SCRIPT).expect("parses").into_ast();
    let announcements = script
        .statements
        .iter()
        .filter_map(|statement| match statement {
            Statement::Announce(announce) => Some(announce.twice),
            _ => None,
        });
    assert_eq!(announcements.collect::<Vec<_>>(), [true]);
}

#[test]
fn visitors_read_and_change_a_tree() {
    let mut script = parse(SCRIPT).expect("parses").into_ast();
    assert_eq!(
        names(&script).into_iter().collect::<Vec<_>>(),
        ["Crewe", "Rugby", "limit"]
    );

    rename(&mut script, "Crewe", "Stafford");
    let output = Parsed::synthetic(script).render();
    assert!(output.contains("SIGNAL Stafford AT limit + 5"), "{output}");
}

// ANCHOR: samples
#[test]
fn whatever_we_print_we_can_parse() {
    use arbitrary::{Arbitrary, Unstructured};

    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut samples = 0;
    for _ in 0..500 {
        // Any source of random bytes will do. This one gives the same bytes on every run.
        let mut bytes = Vec::new();
        for _ in 0..64 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            bytes.extend(state.to_le_bytes());
        }

        // A sample fails when it runs out of bytes, so go on to the next one.
        let Ok(script) = Script::arbitrary(&mut Unstructured::new(&bytes)) else {
            continue;
        };
        let source = Parsed::synthetic(script).render();
        assert!(parse(&source).is_ok(), "{source}");
        samples += 1;
    }
    assert!(samples > 100, "only {samples} samples");
}
// ANCHOR_END: samples
