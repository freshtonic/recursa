# Whitespace and comments

Whitespace and comments are removed before the parser runs. You can discard them, or keep them
beside the tree so that you can print them again.

## Discard them

If you only need the tree, use `ignore`:

```rust,ignore
recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    // …
}
```

## Keep them

To print the source again with its comments, use `trivia`:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../../examples/lighting/src/grammar.rs:trivia}}
}
```

The pretty-printer keeps the entries marked `#[comment(line)]` or `#[comment(block)]`, and
replaces everything else with its own spacing. `BlockComment` uses the `nested`
[matcher](../reference/matchers.md), so a comment can contain another comment.
