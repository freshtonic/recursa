//! The grammar and code behind the "How do I…?" recipes on the Recursa website.

pub mod grammar;

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use grammar::{Expr, Name, Script, Signal};
use recursa::{Parsed, Pretty, PrettyConfig, Visit, VisitBreak, VisitMut, Visitor, VisitorMut};

// ANCHOR: errors
/// Parses a script, or explains the first problem with a line and a column.
pub fn parse(source: &str) -> Result<Parsed<'_, Script<'_>>, String> {
    let lexed = grammar::lex(source);
    if let Some(error) = lexed.errors().next() {
        return Err(at(source, error.span(), "I can't read this"));
    }

    let mut input = lexed.input();
    let parsed = Script::parse_spanned(&mut input).map_err(|error| {
        let message = match error.rejection() {
            Some(rule) => rule.message().to_owned(),
            None => {
                let expected = error.expected().map(friendly).collect::<BTreeSet<_>>();
                let expected = expected.into_iter().collect::<Vec<_>>();
                format!("expected {}", expected.join(" or "))
            }
        };
        at(source, error.span(), &message)
    })?;
    if !input.is_eof() {
        return Err("this isn't a statement I know".to_owned());
    }
    Ok(parsed)
}

/// Turns Recursa's name for an expected token into one for a person.
fn friendly(expected: &str) -> String {
    match expected.strip_prefix("fixed:") {
        Some(token) => format!("`{}`", token.to_lowercase()),
        None if expected.contains("[0-9]+") => "a number".to_owned(),
        None if expected.contains("[A-Za-z_]") => "a name".to_owned(),
        None => "some text in quotes".to_owned(),
    }
}

/// Puts a line and column in front of a message.
fn at(source: &str, span: recursa::Span, message: &str) -> String {
    let before = &source[..span.range().start];
    let line = before.matches('\n').count() + 1;
    let column = before.chars().rev().take_while(|c| *c != '\n').count() + 1;
    format!("{line}:{column}: {message}")
}
// ANCHOR_END: errors

// ANCHOR: visitor
/// Collects every name that a script mentions.
#[derive(Default, recursa::TotalVisitor)]
#[total_visitor(dispatch = [grammar::Name<'static>], error = ())]
struct Names(BTreeSet<String>);

impl<'input> Visitor<Name<'input>> for Names {
    type Error = ();

    fn enter(&mut self, name: &Name<'input>) -> ControlFlow<VisitBreak<()>> {
        self.0.insert(name.text.text().to_owned());
        ControlFlow::Continue(())
    }
}

/// Returns every name that a script mentions.
pub fn names(script: &Script<'_>) -> BTreeSet<String> {
    let mut names = Names::default();
    let _ = script.visit(&mut names);
    names.0
}
// ANCHOR_END: visitor

// ANCHOR: visitor_mut
/// Gives every signal called `from` a new name.
#[derive(recursa::TotalVisitorMut)]
#[total_visitor_mut(dispatch = [grammar::Signal<'static>], error = ())]
struct Rename {
    from: &'static str,
    to: &'static str,
}

impl<'input> VisitorMut<Signal<'input>> for Rename {
    type Error = ();

    fn enter_mut(&mut self, signal: &mut Signal<'input>) -> ControlFlow<VisitBreak<()>> {
        if signal.name.text.text() == self.from {
            signal.name.text = grammar::NameText::new(self.to);
        }
        ControlFlow::Continue(())
    }
}

/// Renames a signal wherever a script sets it.
pub fn rename(script: &mut Script<'_>, from: &'static str, to: &'static str) {
    let _ = script.visit_mut(&mut Rename { from, to });
}
// ANCHOR_END: visitor_mut

// ANCHOR: evaluate
/// Works out an expression that has only numbers in it.
pub fn evaluate(expr: &Expr<'_>) -> Option<i64> {
    Some(match expr {
        Expr::Number(number) => number.digits.text().parse().ok()?,
        Expr::Name(_) => return None,
        Expr::Group(inner) => evaluate(inner)?,
        Expr::Negative(inner) => -evaluate(inner)?,
        Expr::Multiply(left, right) => evaluate(left)? * evaluate(right)?,
        Expr::Add(left, right) => evaluate(left)? + evaluate(right)?,
        Expr::Subtract(left, right) => evaluate(left)? - evaluate(right)?,
    })
}
// ANCHOR_END: evaluate

// ANCHOR: format
/// Formats a script to fit 40 columns, and keeps its comments.
pub fn format(source: &str) -> Result<String, String> {
    parse(source)?
        .try_render_with(PrettyConfig::new(40, 2))
        .map_err(|conflict| format!("can't place a comment: {:?}", conflict.kind()))
}
// ANCHOR_END: format
