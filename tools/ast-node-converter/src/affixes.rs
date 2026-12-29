//! Rewrites the removed `#[tok(...)]` attribute as `#[token]`, `#[prefix]` and `#[suffix]`,
//! `#[group(A, this, B)]` as `#[group(prefix(A), suffix(B))]`, and `#[presence(A, B)]` as
//! `#[presence(A B)]`.
//!
//! The rewrite works on text rather than on parsed Rust, so it also covers grammars inside string
//! literals, templates and Markdown fences. It keeps the meaning of each attribute exactly.

/// Counts what one rewrite did.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct AffixReport {
    /// The number of attributes rewritten.
    pub converted: usize,
    /// The line and reason of each attribute left as it was.
    pub unsupported: Vec<String>,
}

/// What an attribute is written on, read from the source after it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Target {
    Fieldless,
    Body,
    List,
    Field,
}

/// Rewrites every `#[tok(...)]`, `#[group(A, this, B)]` and `#[presence(A, B)]`, also in a
/// `config_attr` or `cfg_attr`.
///
/// A `tok` in a line comment is rewritten too, because it usually shows grammar source.
pub fn convert_affixes(source: &str) -> (String, AffixReport) {
    let mut report = AffixReport::default();
    let mut output = String::with_capacity(source.len());
    let mut copied = 0;
    let mut search = 0;
    while let Some(found) = source[search..].find("#[") {
        let start = search + found;
        search = start + 2;
        let Some(end) = matching(source, start + 1) else {
            continue;
        };
        let attribute = &source[start + 2..end];
        let conditional = ["config_attr(", "cfg_attr("]
            .iter()
            .any(|name| attribute.starts_with(name));
        let renamed = [
            ("group(", rewrite_group as fn(&[String]) -> Option<String>),
            ("presence(", rewrite_presence),
        ]
        .into_iter()
        .find_map(|(call, rewrite)| {
            let at = if attribute.starts_with(call) {
                0
            } else {
                conditional.then(|| nested(attribute, call)).flatten()?
            };
            let name = start + 2 + at;
            let open = name + call.len() - 1;
            let close = matching(source, open)?;
            let replacement = rewrite(&split_entries(&source[open + 1..close]))?;
            Some((name, close, replacement))
        });
        if let Some((name, close, replacement)) = renamed {
            report.converted += 1;
            output.push_str(&source[copied..name]);
            output.push_str(&replacement);
            copied = close + 1;
            search = close + 1;
            continue;
        }
        let tok = if attribute.starts_with("tok(") {
            start + 2
        } else if let Some(at) = conditional.then(|| nested(attribute, "tok(")).flatten() {
            start + 2 + at
        } else {
            continue;
        };
        let line = source[..start].matches('\n').count() + 1;
        let Some(close) = matching(source, tok + 3) else {
            continue;
        };
        let entries = split_entries(&source[tok + 4..close]);
        let rewritten = target_after(source, end + 1)
            .ok_or("cannot tell what it is on")
            .and_then(|target| rewrite(&entries, target));
        let attributes = match rewritten {
            Ok(attributes) => attributes,
            Err(reason) => {
                report.unsupported.push(format!("line {line}: {reason}"));
                continue;
            }
        };
        report.converted += 1;
        if conditional {
            output.push_str(&source[copied..tok]);
            output.push_str(&attributes.join(", "));
            copied = close + 1;
        } else {
            let line_start = source[..start].rfind('\n').map_or(0, |at| at + 1);
            let indent = &source[line_start..start];
            let separator = if indent.trim().is_empty() {
                format!("\n{indent}")
            } else {
                " ".to_owned()
            };
            output.push_str(&source[copied..start]);
            let attributes = attributes
                .iter()
                .map(|attribute| format!("#[{attribute}]"))
                .collect::<Vec<_>>();
            output.push_str(&attributes.join(&separator));
            copied = end + 1;
        }
        search = end + 1;
    }
    output.push_str(&source[copied..]);
    (output, report)
}

/// Rewrites the arguments `A, this, B` of a group, or returns nothing if they have another form.
fn rewrite_group(entries: &[String]) -> Option<String> {
    let [open, this, close, options @ ..] = entries else {
        return None;
    };
    (this == "this").then(|| {
        let mut arguments = vec![format!("prefix({open})"), format!("suffix({close})")];
        arguments.extend(options.iter().cloned());
        format!("group({})", arguments.join(", "))
    })
}

/// Rewrites the tokens `A, B` of a presence, or returns nothing if there is only one entry.
fn rewrite_presence(entries: &[String]) -> Option<String> {
    (entries.len() > 1).then(|| format!("presence({})", entries.join(" ")))
}

/// Finds the start of `call`, such as `tok(`, as a whole word inside a conditional attribute.
fn nested(attribute: &str, call: &str) -> Option<usize> {
    attribute.match_indices(call).map(|(at, _)| at).find(|at| {
        attribute[..*at]
            .chars()
            .next_back()
            .is_some_and(|before| before == '(' || before == ',' || before.is_whitespace())
    })
}

/// Returns the offset after the string literal at the start of `source`, if there is one.
///
/// A grammar inside an ordinary Rust string has escaped quotes, so `\"a\"` is a literal too.
fn string_end(source: &str) -> Option<usize> {
    if let Some(rest) = source.strip_prefix("\\\"") {
        return rest.find("\\\"").map(|end| end + 4);
    }
    let rest = source.strip_prefix('"')?;
    let mut escaped = false;
    for (offset, character) in rest.char_indices() {
        match character {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return Some(offset + 2),
            _ => {}
        }
    }
    None
}

/// Returns the offset of the bracket that closes the one at `open`, skipping string literals.
fn matching(source: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut at = open;
    while let Some(character) = source[at..].chars().next() {
        if let Some(length) = string_end(&source[at..]) {
            at += length;
            continue;
        }
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
        at += character.len_utf8();
    }
    None
}

/// Splits a comma-separated token list, keeping `optional(...)` groups and strings whole.
fn split_entries(tokens: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    let mut at = 0;
    while let Some(character) = tokens[at..].chars().next() {
        if let Some(length) = string_end(&tokens[at..]) {
            at += length;
            continue;
        }
        match character {
            ',' if depth == 0 => {
                entries.push(&tokens[start..at]);
                start = at + 1;
            }
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        at += character.len_utf8();
    }
    entries.push(&tokens[start..]);
    entries
        .into_iter()
        .map(|entry| entry.trim().to_owned())
        .filter(|entry| !entry.is_empty())
        .collect()
}

/// Rewrites one `optional(A, B)` group, or returns a plain token unchanged.
fn entry_text(entry: &str) -> String {
    match entry
        .strip_prefix("optional(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        Some(tokens) => format!("optional({})", split_entries(tokens).join(" ")),
        None => entry.to_owned(),
    }
}

/// Builds the replacement attributes for one token list on a known target.
fn rewrite(entries: &[String], target: Target) -> Result<Vec<String>, &'static str> {
    let join = |entries: &[String]| {
        entries
            .iter()
            .map(|entry| entry_text(entry))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let anchors = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| *entry == "this" || *entry == "this_each")
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    match (anchors.as_slice(), target) {
        ([], _) if entries.is_empty() => Err("it names no token"),
        ([], Target::Fieldless) => Ok(vec![format!("token({})", join(entries))]),
        ([], Target::Body | Target::List) => Ok(vec![format!("prefix({})", join(entries))]),
        ([], Target::Field) => Ok(vec![format!("prefix(always({}))", join(entries))]),
        ([_], Target::Fieldless) => Err("`this` has no value here"),
        ([anchor], _) => {
            let each = if entries[*anchor] == "this_each" {
                "_each"
            } else {
                ""
            };
            let (before, after) = (&entries[..*anchor], &entries[*anchor + 1..]);
            let mut attributes = Vec::new();
            if !before.is_empty() {
                attributes.push(format!("prefix{each}({})", join(before)));
            }
            if !after.is_empty() {
                attributes.push(format!("suffix{each}({})", join(after)));
            }
            if attributes.is_empty() {
                Err("it names no token")
            } else {
                Ok(attributes)
            }
        }
        _ => Err("it has more than one `this`"),
    }
}

/// Reads what follows an attribute, after any other attributes and comments.
fn target_after(source: &str, mut at: usize) -> Option<Target> {
    loop {
        let rest = &source[at..];
        let trimmed = rest.trim_start();
        at += rest.len() - trimmed.len();
        if trimmed.starts_with("\\n") {
            // An escaped line break, in a grammar inside an ordinary Rust string.
            at += 2;
        } else if trimmed.starts_with("//") {
            at += trimmed.find('\n')?;
        } else if trimmed.starts_with("#[") {
            at = matching(source, at + 1)? + 1;
        } else {
            break;
        }
    }
    let mut rest = &source[at..];
    if let Some(after) = rest.strip_prefix("pub") {
        if after.starts_with('(') {
            rest = source[matching(source, at + 3)? + 1..].trim_start();
        } else if after.starts_with(char::is_whitespace) {
            rest = after.trim_start();
        }
    }
    let word_end = rest
        .find(|character: char| {
            !(character.is_alphanumeric() || character == '_' || character == '#')
        })
        .unwrap_or(rest.len());
    let word = &rest[..word_end];
    let after = rest[word_end..].trim_start();
    if word == "struct" {
        let name_end =
            after.find(|character: char| !(character.is_alphanumeric() || character == '_'))?;
        return Some(if after[name_end..].trim_start().starts_with(';') {
            Target::Fieldless
        } else {
            Target::Body
        });
    }
    if after.starts_with(':') && !after.starts_with("::") {
        return Some(field_type(after[1..].trim_start()));
    }
    if word.is_empty() {
        return None;
    }
    // An attribute that starts its line is on a variant; one inside parentheses is on a field.
    if inside_parentheses(source, at) {
        return Some(field_type(rest));
    }
    if after.starts_with('(') || after.starts_with('{') {
        Some(Target::Body)
    } else {
        Some(Target::Fieldless)
    }
}

/// Classifies a field by the outermost shape of its type.
fn field_type(ty: &str) -> Target {
    let ty = ty.strip_prefix("boxed!(").unwrap_or(ty);
    if ty.starts_with("one_or_many!") || ty.starts_with("zero_or_many!") {
        Target::List
    } else {
        Target::Field
    }
}

/// Reports whether the innermost open bracket before `at` is a parenthesis.
fn inside_parentheses(source: &str, at: usize) -> bool {
    let mut depth = 0usize;
    for character in source[..at].chars().rev() {
        match character {
            ')' | ']' | '}' => depth += 1,
            '(' | '[' | '{' if depth > 0 => depth -= 1,
            '(' => return true,
            '[' | '{' => return false,
            _ => {}
        }
    }
    false
}
