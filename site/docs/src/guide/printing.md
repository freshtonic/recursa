# Pretty-printing

`Pretty` prints a tree as source text. Add it to `derives(…)`.

| Method | Comments | Use it for |
|---|---|---|
| `render()` | Left out | Trees that you built or changed |
| `try_render()` | Kept | Formatting existing source |

`try_render()` returns an error if a comment has no safe place in the output. It never
drops a comment silently.

Both methods have a `_with` version that takes a `PrettyConfig`, where you set the line
width and the indentation.

`render()` also has a mapped version, `render_mapped()`. It returns a source map that links
the printed text to the tree.

## Control the layout

Defaults go in the `grammar!` macro:

```rust,ignore
pretty(max_width = 60, indent = 2, breaks = hinted),
```

To control one node or field, use the `#[pretty(…)]` attribute. See
[Control line breaks](../how-to/line-breaks.md) for an example and
[Pretty-printing layout](../reference/pretty-layout.md) for every option.

This is the end of the guide. For specific tasks, see [How do I…?](../how-to/index.md).
