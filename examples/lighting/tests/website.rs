//! Checks the samples in trees.txt and errors.txt, which the website shows.

use recursa_example_lighting::grammar::{Expr, Mode, Statement};
use recursa_example_lighting::parse;

/// Returns the input and the expected output of each sample in a file.
fn samples(file: &str) -> Vec<(&str, &str)> {
    file.split("\nANCHOR: ")
        .skip(1)
        .map(|sample| {
            let (_, sample) = sample.split_once('\n').expect("a name");
            let (sample, _) = sample.split_once("\nANCHOR_END: ").expect("an end");
            sample.split_once("\n\n").expect("a blank line")
        })
        .collect()
}

/// Writes one line of a tree, indented by its depth.
fn line(tree: &mut String, depth: usize, text: &str) {
    tree.push_str(&format!("{}{text}\n", "  ".repeat(depth)));
}

/// Writes an expression with its operands below it. The label is the name of the field, if any.
fn expr(tree: &mut String, depth: usize, label: &str, value: &Expr<'_>) {
    let (name, operands) = match value {
        Expr::Number(number) => (format!("Number {}", number.digits.text()), vec![]),
        Expr::Name(name) => (format!("Name {}", name.text.text()), vec![]),
        Expr::Negative(inner) => ("Negative".to_owned(), vec![inner]),
        Expr::Multiply(left, right) => ("Multiply".to_owned(), vec![left, right]),
        Expr::Add(left, right) => ("Add".to_owned(), vec![left, right]),
        Expr::Subtract(left, right) => ("Subtract".to_owned(), vec![left, right]),
    };
    line(tree, depth, &format!("{label}{name}"));
    for operand in operands {
        expr(tree, depth + 1, "", operand);
    }
}

/// Writes a statement in the short form that the website uses.
fn statement(statement: &Statement<'_>) -> String {
    let mut tree = String::new();
    match statement {
        Statement::Let(value) => {
            line(&mut tree, 0, "Let");
            line(&mut tree, 1, &format!("name: {}", value.name.text.text()));
            expr(&mut tree, 1, "value: ", &value.value);
        }
        Statement::Light(light) => {
            line(&mut tree, 0, "Light");
            line(&mut tree, 1, &format!("name: {}", light.name.text.text()));
            expr(&mut tree, 1, "brightness: ", &light.brightness);
            match &light.modes {
                None => line(&mut tree, 1, "modes: None"),
                Some(modes) => {
                    line(&mut tree, 1, "modes: Some");
                    for mode in modes.modes.iter() {
                        let name = match mode {
                            Mode::Steady => "Steady",
                            Mode::Flashing => "Flashing",
                            Mode::Dimmed => "Dimmed",
                        };
                        line(&mut tree, 2, name);
                    }
                }
            }
        }
        Statement::Announce(announce) => {
            line(&mut tree, 0, "Announce");
            let message = announce.message.text.text();
            line(&mut tree, 1, &format!("message: {message}"));
            line(&mut tree, 1, &format!("twice: {}", announce.twice));
        }
    }
    tree
}

#[test]
fn the_trees_on_the_website_are_correct() {
    let samples = samples(include_str!("../trees.txt"));
    assert_eq!(samples.len(), 5);
    for (source, tree) in samples {
        let script = parse(source).expect("parses").into_ast();
        let [parsed] = script.statements.as_slice() else {
            panic!("one statement: {source}");
        };
        assert_eq!(statement(parsed).trim_end(), tree, "{source}");
    }
}

#[test]
fn the_errors_on_the_website_are_correct() {
    let samples = samples(include_str!("../errors.txt"));
    assert_eq!(samples.len(), 3);
    for (source, message) in samples {
        assert_eq!(parse(source).err().as_deref(), Some(message), "{source}");
    }
}
