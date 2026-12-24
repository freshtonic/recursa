# Whitespace and comments

The parser never sees whitespace and comments. You can either discard them or keep them
beside the tree.

## Discard them

Use `ignore` if you only need the tree:

```rust,ignore
recursa::tokens! {
    ignore = r"[ \t\n\r]+",
    // …
}
```

## Keep them

Use `trivia` if you want to print the source again with its comments:

```rust,ignore
recursa::tokens! {
    // …
{{#include ../../../../examples/lighting/src/grammar.rs:trivia}}
}
```

Mark comments with `#[comment(line)]` or `#[comment(block)]`. The pretty-printer keeps
those and replaces everything else with its own spacing.

`BlockComment` uses the `nested` matcher, so a comment can contain another comment.

Next: [Nodes](nodes.md)
