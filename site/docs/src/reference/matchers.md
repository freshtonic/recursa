# Matchers

A matcher finds a token that a regular expression can't describe. There are five:

| Matcher | What it matches |
|---|---|
| `nested(opener, closer)` | A region that can contain itself, such as `/* a /* b */ */` |
| `same_delimiter(opener)` | A region that ends with the same text it started with, such as `$tag$ … $tag$` |
| `next_exclusion(pattern, excluded)` | A pattern that must not be followed by certain characters |
| `operator_run(…)` | A run of operator characters |
| `physical_line(prefix)` | A whole line that starts with a prefix |

You [can't write your own matcher](../how-it-works/lexer.md#why-there-are-no-custom-lexer-functions)
in Rust code.

## Use a matcher

To keep the matched text, declare the matcher in `matchers`. Then add a field with
`#[lex(matcher)]` whose type has the same name:

```rust,ignore
recursa::tokens! {
    matchers {
        DollarString => same_delimiter(opener = r"\$(?:[A-Za-z_][A-Za-z0-9_]*)?\$"),
        Number => next_exclusion(pattern = r"[0-9]+", excluded = r"[A-Za-z0-9_]"),
        MetaCommand => physical_line(prefix = r"\\[A-Za-z]+"),
    }
}

recursa::ast_node! {
    pub struct Text {
        #[lex(matcher)]
        pub value: DollarString,
    }
}
```

To skip the matched text, use the matcher in `ignore` or `trivia`.

Every matcher can also have a `priority`, which works
[in the same way](tokens.md#which-token-wins) as for a pattern.

## Unterminated regions

If the end of a `nested` or `same_delimiter` region is missing, the lexer reports an error.
The error covers the text from the opener to the end of the input.

To accept the rest of the input as the region instead, add
`unterminated = to_end_of_input`:

```rust,ignore
BlockComment => nested(opener = "/*", closer = "*/", unterminated = to_end_of_input),
```

## next_exclusion

`excluded` is optional. Without it, the matcher accepts every match of its pattern.

If an excluded character follows the match, the lexer reports `RCA4004`. For example,
`Number` above rejects `12abc`.

You can use this to limit the size of a number. Write a pattern that matches only the values you
allow, and exclude a digit after it. This token accepts `$0` to `$255`:

```rust,ignore
Param => next_exclusion(
    pattern = r"\$(?:25[0-5]|2[0-4][0-9]|1[0-9]{2}|[0-9]{1,2})",
    excluded = r"[0-9]"
),
```

## operator_run

This matcher is for languages where users can define their own operators, such as
PostgreSQL's SQL. It has four arguments:

| Argument | Meaning |
|---|---|
| `characters` | The characters that can be in an operator |
| `fences` | Text that ends the operator, such as the start of a comment |
| `trailing` | Characters that are removed from the end of the operator |
| `qualifying` | Characters that prevent that removal if the operator contains one of them |

Fences also apply to operators that you declare in `punctuation`. If a comment starts at the fence,
a fixed operator that would include the start of the comment isn't matched, unless another
`operator_run` matches all of its text.

## physical_line

The match includes the line ending, which can be LF, CRLF or CR. On the last line, it goes
to the end of the input.
