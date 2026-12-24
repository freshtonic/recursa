# Format source and keep comments

Parse the source, then print the `Parsed` value with `try_render` or `try_render_with`:

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:format}}
```

Before:

```text
{{#include ../../../../examples/lighting/evening.lights}}
```

After:

```text
{{#include ../../../../examples/lighting/evening.formatted.lights}}
```

This needs two things in the grammar:

- `Pretty` in `derives(…)`
- comments declared in `trivia`, as shown in [Allow comments](comments.md)

[Comments in printed output](../reference/pretty-comments.md) explains where each comment
goes.
