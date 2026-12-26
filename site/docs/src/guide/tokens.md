# Fixed tokens

A fixed token always has the same text, such as a keyword or a comma.

## Declare keywords and punctuation

Declare each fixed token in the `tokens!` macro:

```rust,ignore
recursa::tokens! {
    // …
    keywords {
        LET => "let",
        LIGHT => "light",
    }
    punctuation {
        EQUALS => "=", spacing = around,
        SEMICOLON => ";",
    }
}
```

The rest of the grammar refers to the token by the name on the left. `spacing` is a hint for the
[pretty-printer](printing.md) and doesn't affect parsing.

## Choose how keywords match

`keyword_matching` in the `grammar!` macro decides whether case matters:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:grammar}}
```

With `ascii_insensitive`, `light`, `LIGHT` and `Light` are the same keyword. With
`sensitive`, only the declared spelling matches. Names aren't affected and keep the case that the author
typed.
