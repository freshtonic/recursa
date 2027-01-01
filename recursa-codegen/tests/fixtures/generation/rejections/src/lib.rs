pub mod grammar;

/// Folds an option name as PostgreSQL's scanner does: a quoted name keeps its spelling, and an
/// unquoted one is lowercased.
pub fn fold_name(raw: &str) -> Option<std::borrow::Cow<'_, str>> {
    match raw.strip_prefix('"').and_then(|inner| inner.strip_suffix('"')) {
        Some(inner) => Some(std::borrow::Cow::Borrowed(inner)),
        None => Some(std::borrow::Cow::Owned(raw.to_ascii_lowercase())),
    }
}

/// Spells an escaped option name as the quoted name it stands for. The fixture's escape
/// character only marks a letter, so `U&"pa!th"` with the escape `'!'` is `"path"`, and a name
/// with no escape clause (the empty text) is the name itself. An escape string of other than
/// one character gives no text, as an escape that `parser.c` refuses names nothing.
pub fn spell_escaped(parts: &[&str]) -> Option<String> {
    let [name, escape] = parts else {
        return None;
    };
    let inner = name.get(2..)?.strip_prefix('"')?.strip_suffix('"')?;
    if escape.is_empty() {
        return Some(format!("\"{inner}\""));
    }
    let escape = escape.strip_prefix('\'')?.strip_suffix('\'')?;
    let mut characters = escape.chars();
    let character = characters.next()?;
    if characters.next().is_some() {
        return None;
    }
    Some(format!("\"{}\"", inner.replace(character, "")))
}

/// Folds a width to the range it falls in, as the `opt_float` action reads its `Iconst`: below 1,
/// within the limit, or above 64.
pub fn width_class(raw: &str) -> Option<&'static str> {
    let width = raw.parse::<u64>().ok()?;
    Some(match width {
        0 => "zero",
        1..=64 => "fits",
        _ => "wide",
    })
}

/// The refusal of a pair that is not two names.
pub static TWO_NAMES: recursa::RejectionNote = recursa::RejectionNote::new(
    "Pair",
    Some("42601"),
    "a pair holds exactly two names",
    None,
    "gram.y REL_17_11 15002, a_expr",
);

/// The refusal of a list of more than two names.
pub static AT_MOST_TWO: recursa::RejectionNote = recursa::RejectionNote::new(
    "Bound",
    Some("42601"),
    "a frame holds at most two names",
    None,
    "fixture",
);

/// Refuses a pair that is not two names, at the extent of its list.
pub fn two_names(pair: &grammar::Pair<'_>) -> Result<(), recursa::Refusal> {
    if pair.names.len() == 2 {
        Ok(())
    } else {
        Err(recursa::Refusal::new(&TWO_NAMES).at_field(0))
    }
}

/// Refuses a frame of more than two names, at the extent of the whole bound.
pub fn at_most_two(bound: &grammar::Bound<'_>) -> Result<(), recursa::Refusal> {
    match bound {
        grammar::Bound::Many(names) if names.len() > 2 => {
            Err(recursa::Refusal::new(&AT_MOST_TWO))
        }
        _ => Ok(()),
    }
}

/// The refusal of a `VARIADIC` direct argument with more than one ordered argument.
pub static ONE_ORDERED: recursa::RejectionNote = recursa::RejectionNote::new(
    "OrderedLists",
    Some("0A000"),
    "a VARIADIC argument takes one ordered argument",
    None,
    "fixture",
);

/// Refuses more than one ordered argument at the extent of the list, and leaves one to the note
/// that the refused form declares.
pub fn one_ordered_argument(lists: &grammar::MismatchedLists<'_>) -> Result<(), recursa::Refusal> {
    if lists.ordered.len() > 1 {
        Err(recursa::Refusal::new(&ONE_ORDERED).at_field(1))
    } else {
        Ok(())
    }
}
