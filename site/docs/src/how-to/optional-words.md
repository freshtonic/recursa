# Accept an optional word

There are two ways, depending on whether you need to know that the word was there:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:optional}}
```

- `optional(PLEASE)` accepts the word and discards it. The tree has no field for it.
- `#[presence(TWICE)]` sets a `bool` field to `true` if the word was there.

![Railroad diagram of an announcement: the word announce, a message, an optional word please, an optional word twice, and a semicolon](../assets/railroad-announce.svg)

Either form can list several tokens, as in `optional(OR, REPLACE)`. The input must then
have all of them or none of them.

`#[presence(…)]` can also go on a field with its own `#[tok(…)]` attribute, if the optional
word has required tokens around it.
