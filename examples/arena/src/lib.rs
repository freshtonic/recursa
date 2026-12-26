//! The code behind the "Store a tree in an arena" page on the Recursa website.

pub mod grammar;

// ANCHOR: read
/// Returns the highest level in a list such as `40, 60, 5`.
pub fn highest(source: &str) -> Result<Option<u32>, recursa::ParseError> {
    let lexed = grammar::lex(source);
    let mut input = lexed.input();
    let parsed = grammar::Levels::parse(&mut input)?;

    let levels = parsed.ast();
    Ok(levels
        .items
        .iter()
        .filter_map(|level| level.digits.text().parse().ok())
        .max())
}
// ANCHOR_END: read
