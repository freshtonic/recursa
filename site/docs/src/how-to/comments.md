# Allow comments

Declare comments in the `trivia` section of `tokens!`, together with whitespace:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../../examples/lighting/src/grammar.rs:trivia}}
}
```

This allows line comments that start with `--`, and block comments that can contain other
block comments.

If you never need the comments again, use `ignore` instead of `trivia` and leave out the
`#[comment(…)]` attributes. [Whitespace and comments](../guide/whitespace.md) explains the
difference.
