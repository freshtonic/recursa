# The tokens! macro

A grammar has one `tokens!` macro. It can have these sections:

| Section | Contents |
|---|---|
| `keywords` | Words with fixed text. Follows the `keyword_matching` setting |
| `punctuation` | Symbols with fixed text |
| `ignore` | Text between tokens to discard |
| `trivia` | Text between tokens to keep beside the tree |
| `matchers` | Tokens that use a [matcher](matchers.md) |
| `literals`, `lexer_tokens` | Patterns declared here instead of on a field |
| `precedence` | [Operator levels](precedence.md) |
| `lookahead` | [Lookahead filters](conflicts.md#lookahead-filters) |
| `categories`, `flags`, `admissions` | [Sets of keywords](keyword-sets.md) |

## Fixed tokens

Each entry is `NAME => "text"`. An entry can also set `spacing`, which tells the
pretty-printer where to put spaces:

```rust,ignore
punctuation {
    EQUALS => "=", spacing = around,
    COMMA => ",",
}
```

| Spacing | Effect |
|---|---|
| `auto` | Decided from the text of the token. This is the default |
| `tight` | No space on either side |
| `before` | A space before |
| `after` | A space after |
| `around` | A space on both sides |

A keyword can use only `auto` or `around`.

## ignore and trivia

`ignore` takes one pattern, or a block of named entries:

```rust,ignore
ignore = r"[ \t\n\r]+",
```

```rust,ignore
ignore {
    BlockComment => nested(opener = "/*", closer = "*/"),
}
```

`trivia` takes named entries. Each value is a pattern or a matcher:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../../examples/lighting/src/grammar.rs:trivia}}
}
```

`#[comment(line)]` and `#[comment(block)]` mark an entry as a comment, so that the
pretty-printer can keep it. An entry without either attribute is treated as whitespace.

To read the comments in your own code, call `trivia_gaps()` on the result of `lex` or on
`parsed.root()`. It returns the gaps before, between and after the tokens. Each gap has its exact
text, and `trivia()` returns the comments and whitespace in it, with their kind, text and position.

## Which token wins

When more than one token matches at the same position:

1. The longest match wins.
2. If the lengths are equal, a fixed token wins.
3. If there is still a tie, the higher `priority` wins.

The order of declarations has no effect. If two patterns can still tie, it is a build
error.

## Entries for some builds only

You can put `#[cfg(…)]` on an entry in `keywords`, `matchers`, `literals`, `lexer_tokens`
and `lookahead`, and on a name in `precedence`. When the condition is false, the entry is
ignored everywhere. `matchers`, `literals` and `lexer_tokens` also accept `#[cfg_attr(…)]`. To give an entry two forms, write it twice with opposite conditions:

```rust,ignore
keywords {
    #[cfg(feature = "v2")]
    JSON => "JSON" in RESERVED,
    #[cfg(not(feature = "v2"))]
    JSON => "JSON" in UNRESERVED,
}
```

Entries in `punctuation`, `ignore`, `categories`, `flags` and `admissions` can't have
conditions. If the condition depends on a language version, use
[`#[config(…)]`](configurations.md) instead.
