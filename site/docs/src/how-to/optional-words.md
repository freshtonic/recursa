# Accept an optional word

It depends on whether your program needs to know that the word was there. Here, `please` makes
no difference to the announcement, but `twice` does:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:optional}}
```

- `optional(PLEASE)` accepts the word and discards it. The tree has no field for it.
- `#[presence(TWICE)]` sets a `bool` field to `true` if the word was there.

![Railroad diagram of an announcement: the word announce, a message, an optional word please, an optional word twice, and a semicolon](../assets/railroad-announce.svg)

Either form can list several tokens, as in `optional(OR REPLACE)` or `#[presence(OR, REPLACE)]`. The
input must then have all of them or none of them.

If the optional word has required tokens around it, `#[presence(…)]` can go on a field with its own
`#[prefix(…)]` and `#[suffix(…)]`.

When the pretty-printer prints a tree that has no source, it prints `twice` if the field is `true`
and always leaves out `please`.
