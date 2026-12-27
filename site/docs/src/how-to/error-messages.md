# Write good error messages

A parse error has a position, `span()`, and the tokens that would have been valid there,
`expected()`. If a [rejection rule](refuse-combinations.md) caused the error, `rejection()` returns
the message that you wrote. This function turns all of that into a line, a column and a sentence:

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:errors}}
```

These are three pieces of invalid input, each with its message:

```text
{{#include ../../../../examples/lighting/errors.txt:missing}}
```

```text
{{#include ../../../../examples/lighting/errors.txt:value}}
```

```text
{{#include ../../../../examples/lighting/errors.txt:rejected}}
```

`expected()` returns Recursa's own names for tokens, such as `fixed:AT` for the keyword `at`. The
`friendly` function replaces them with words that your users will understand.
