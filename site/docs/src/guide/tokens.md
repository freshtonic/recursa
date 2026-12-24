# Fixed tokens

The guide uses one example throughout: a small language that controls lights and makes
announcements.

```text
{{#include ../../../../examples/lighting/evening.lights}}
```

The complete grammar is in the
[lighting example](https://github.com/freshtonic/recursa/tree/main/examples/lighting).

## Declare keywords and punctuation

A fixed token always has the same text. Declare each one in the `tokens!` macro:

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

The name on the left is how the rest of the grammar refers to the token. `spacing` is a
hint for the [pretty-printer](printing.md). It doesn't affect parsing.

## Choose how keywords match

`keyword_matching` in the `grammar!` macro decides whether case matters:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:grammar}}
```

With `ascii_insensitive`, `light`, `LIGHT` and `Light` are the same keyword. With
`sensitive`, only the declared spelling matches. The setting applies to keywords only, so
names keep the case that the author typed.

Next: [Tokens with text](content-tokens.md)
