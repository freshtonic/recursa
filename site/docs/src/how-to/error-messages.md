# Write good error messages

An error tells you:

- where it happened (`span()`)
- which tokens would have been valid there (`expected()`)
- the message of a [rejection rule](refuse-combinations.md), if one caused the error
  (`rejection()`)

This function turns an error into a line, a column and a sentence:

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:errors}}
```

It produces messages like these:

```text
1:14: expected `at`
2:9: expected `(` or `-` or a name or a number
```

Recursa's own names for tokens are meant for people who write grammars. For example, the
keyword `at` is called `fixed:AT`. The `friendly` function replaces those names with words
that your users will understand.
