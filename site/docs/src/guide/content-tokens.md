# Tokens with text

Names, numbers and strings are different every time, so you need to keep their text.
Declare these tokens with a regular expression on a field:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:content}}
```

This declares two new token types, `Digits` and `NameText`. Each has a `text()` method that
returns the text from the source.

## When two tokens match

The word `light` is a keyword, and it also matches the pattern for a name. Recursa
decides in this order:

1. The longest match wins, so `lighthouse` is a name.
2. If the lengths are equal, a fixed token wins over a pattern, so `light` is a keyword.
3. If two patterns still tie, the higher `priority` wins, as in
   `#[lex(pattern = "…", priority = 2)]`.

The order of the declarations in the file never matters.

## When a pattern isn't enough

Regular expressions can't match text that nests, such as `/* one /* two */ */`. Recursa has
built-in [matchers](../reference/matchers.md) for this and a few similar cases.

Next: [Whitespace and comments](whitespace.md)
