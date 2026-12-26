# Pretty-printing

`Pretty` prints a tree as source text. Add it to `derives(…)`.

## Before you start

- The grammar must skip both spaces and newlines, in `ignore` or `trivia`. The printer adds
  them, so the parser must accept them. Otherwise, the build fails with `RCA3211`.
- An enum with operators needs a way to add parentheses, usually
  [`#[group(…)]`](../reference/precedence.md#parentheses).

## Print a tree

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

## How keywords are printed

A `Parsed` value that came from source keeps the case that the author typed. A tree that you
built or changed has no source, so the printer chooses:

- With `keyword_matching = sensitive`, it prints each keyword as you declared it.
- With `ascii_insensitive`, it prints keywords in capitals, even if you declared them in lower
  case: `LIGHT Pantry AT level + 5`.

## Control the layout

Defaults go in the `grammar!` macro:

```rust,ignore
pretty(max_width = 60, indent = 2, breaks = hinted),
```

To control one node or field, use the `#[pretty(…)]` attribute. See
[Control line breaks](../how-to/line-breaks.md) for an example and
[Pretty-printing layout](../reference/pretty-layout.md) for every option.

This is the end of the guide. For specific tasks, see [How do I…?](../how-to/index.md).
