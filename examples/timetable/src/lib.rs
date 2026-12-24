//! The timetable grammar from the Recursa getting started guide.

pub mod grammar;

// ANCHOR: parse
use grammar::Timetable;

/// Parses a whole timetable, or says what went wrong.
pub fn parse(source: &str) -> Result<Timetable<'_>, String> {
    let lexed = grammar::lex(source);
    if let Some(error) = lexed.errors().next() {
        return Err(format!("unexpected text at {:?}", error.span()));
    }

    let mut input = lexed.input();
    let parsed = Timetable::parse_spanned(&mut input).map_err(|error| error.to_string())?;
    if !input.is_eof() {
        return Err("text after the last train".to_owned());
    }
    Ok(parsed.into_ast())
}
// ANCHOR_END: parse
