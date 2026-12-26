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

The grammar needs `Pretty` in `derives(…)`, and its [comments declared in `trivia`](comments.md).
Each comment is printed [before the syntax that came after it](../reference/pretty-comments.md) in
the source.
