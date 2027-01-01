//! Samples scripts in a home, and checks that each one parses back and makes sense there.

pub mod home;

use std::collections::BTreeSet;

use home::{Expr, Home, Mode, Name, Script, Statement};
use recursa::plausible::{Result, Unstructured, UnstructuredExt};
use recursa::{Plausible, Pretty};

// The test names the context of each form, and adds its `sample` function.

/// A use of a variable, which an earlier statement declares.
impl<'a, 'tree> Plausible<'a, Context<'tree, '_>> for Name<'tree> {
    fn arbitrary_in(input: &mut Unstructured<'a>, cx: &mut Context<'tree, '_>) -> Result<Self> {
        Ok(name(input.choose(&cx.variables)?))
    }
}

impl<'a, 'tree> Plausible<'a, Context<'tree, '_>> for home::MessageText<'tree> {
    fn arbitrary_in(input: &mut Unstructured<'a>, _: &mut Context<'tree, '_>) -> Result<Self> {
        Ok(Self::new(*input.choose(&["\"dinner\"", "\"goodnight\""])?))
    }
}

fn name<'tree>(text: &str) -> Name<'tree> {
    Name { text: home::NameText::new(text) }
}

pub fn declare<'tree>(_: &mut Unstructured, cx: &mut Context<'tree, '_>) -> Result<Name<'tree>> {
    let variable = format!("v{}", cx.variables.len());
    cx.variables.push(variable.clone());
    Ok(name(&variable))
}

pub fn light<'tree>(input: &mut Unstructured, cx: &mut Context<'tree, '_>) -> Result<Name<'tree>> {
    Ok(name(input.choose(cx.lights)?))
}

fn check_expr(expr: &Expr<'_>, variables: &[String], seen: &mut BTreeSet<&'static str>) {
    match expr {
        Expr::Number(_) => {
            seen.insert("number");
        }
        Expr::Name(name) => {
            assert!(variables.iter().any(|variable| variable == name.text.text()));
            seen.insert("variable");
        }
        Expr::Negative(inner) => check_expr(inner, variables, seen),
        Expr::Multiply(left, right) | Expr::Add(left, right) => {
            seen.insert("operator");
            check_expr(left, variables, seen);
            check_expr(right, variables, seen);
        }
        Expr::Subtract(..) => panic!("an omitted variant is never sampled"),
    }
}

fn check(script: &Script<'_>, lights: &[&str], seen: &mut BTreeSet<&'static str>) {
    let mut variables = Vec::new();
    for statement in &script.statements {
        let light = match statement {
            Statement::Announce(announce) => {
                assert_ne!(announce.text.text(), "\"\"", "the hand-written sampler makes the text");
                seen.insert(if announce.twice { "twice" } else { "once" });
                if let Some(volume) = &announce.volume {
                    seen.insert(if matches!(volume, Expr::Add(..)) { "loud sum" } else { "loud" });
                }
                continue;
            }
            Statement::Let(item) => {
                check_expr(&item.value, &variables, seen);
                variables.push(item.name.text.text().to_owned());
                continue;
            }
            Statement::Light(light) => light,
            Statement::Quietly(later) => {
                seen.insert("quietly");
                &later.value
            }
        };
        assert!(lights.contains(&light.name.text.text()), "the light exists");
        if let Some(brightness) = &light.brightness {
            check_expr(brightness, &variables, seen);
        }
        for mode in light.modes.iter().flat_map(|modes| modes.modes.iter()) {
            assert!(!matches!(mode, Mode::Broken), "an implausible variant is never sampled");
            seen.insert("mode");
        }
    }
}

fn entropy(seed: u64) -> Vec<u8> {
    let mut state = 0x2545_f491_4f6c_dd1d ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut bytes = Vec::new();
    for _ in 0..64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.extend(state.to_le_bytes());
    }
    bytes
}

fn main() {
    let mut seen = BTreeSet::new();
    let mut samples = 0;
    for seed in 0..1_000 {
        let lights: &[&str] = if seed % 4 == 0 { &[] } else { &["hall", "kitchen"] };
        let context = Home { lights, variables: Vec::new() };
        samples += usize::from(sample(&entropy(seed), context, |script| {
            check(script, lights, &mut seen);
        }));
    }
    assert!(samples > 500, "only {samples} samples");
    let expected = ["loud", "loud sum", "mode", "number", "once", "operator", "quietly", "twice", "variable"];
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), expected);

    // No bytes at all still give a value, or an error, and never an endless recursion.
    sample(&[], Home { lights: &[], variables: Vec::new() }, |_| {});
    sample(&[255; 4096], Home { lights: &["hall"], variables: Vec::new() }, |_| {});
    println!("plausible-ok");
}
