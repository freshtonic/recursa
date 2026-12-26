# Allow comments

Declare comments in the `trivia` section of `tokens!`, together with whitespace:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../../examples/lighting/src/grammar.rs:trivia}}
}
```

The grammar now accepts line comments that start with `--`, and block comments that can contain
other block comments.

The comments are [kept beside the tree](../guide/whitespace.md). If you never need them again, use
`ignore` instead of `trivia` and leave out the `#[comment(…)]` attributes.
