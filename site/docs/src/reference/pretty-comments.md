# Comments in printed output

The `try_render` methods keep comments. The `render` methods leave them out.

| Method | Comments | Source map |
|---|---|---|
| `render`, `render_with` | Left out | No |
| `render_mapped`, `render_mapped_with` | Left out | Yes |
| `try_render`, `try_render_with` | Kept | No |
| `try_render_mapped`, `try_render_mapped_with` | Kept | Yes |

Comments must be [declared in `trivia`](../how-to/comments.md). They are part of a `Parsed`
value. A tree that you build in code, or take out with `into_ast()`, has none.

## Where comments go

Every comment is printed once, in the original order, with its exact text. All other spacing
is replaced, and lines end with LF.

- A comment is printed before the syntax that came after it in the source.
- A block comment stays on the same line as the text before it, after one space.
- A line comment also follows the text before it, after one space. A line break always comes
  after it, so the group that contains it breaks over several lines.

```text
select a /* c */, b from t      →  select a /* c */, b from t
select a, -- c                  →  select a,
  b from t                         -- c
                                   b
                                   from t
```

## When a comment can't be placed

The `try_render` methods return a `PrettyConflict` if they can't keep a comment without
moving it or damaging the syntax around it. The error has a kind and the position of the
comment:

| Kind | Cause |
|---|---|
| `LineCommentInTightBoundary` | A line comment is between two tokens that must stay on one line |
| `UnclassifiedTrivia` | A `trivia` entry isn't marked as a comment but matched something other than whitespace |
| `Reordered` | A handwritten `Pretty` implementation prints the source in a different order |
