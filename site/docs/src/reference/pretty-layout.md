# Pretty-printing layout

You control how [`Pretty`](../guide/printing.md) lays out text in three places:

- the `pretty(…)` setting in `grammar!`
- `#[pretty(…)]` on a node, a variant or a field
- the [`spacing`](tokens.md#fixed-tokens) of each fixed token

The caller can also choose the width and the indentation, with the `_with` methods.

## Grammar settings

```rust,ignore
pretty(max_width = 60, indent = 2, breaks = hinted),
```

| Setting | Default | Meaning |
|---|---|---|
| `max_width` | `88` | The line width, if the caller doesn't give one |
| `indent` | `2` | The number of spaces in one level of indentation, if the caller doesn't give one |
| `breaks` | `any` | Where a line can break. See below |

With `breaks = any`, a line can break between any two tokens. With `breaks = hinted`, it can break
only in these places:

- where a `#[pretty(…)]` attribute allows it
- between the items of a list
- just inside a pair of brackets

This is the same statement at a width of 20:

```text
breaks = any              breaks = hinted

light Kitchen             light Kitchen at level + 5 with
at level + 5                flashing,
with                        dimmed;
  flashing,
  dimmed;
```

`any` keeps lines short. `hinted` keeps related words together, but a line can be wider than the
limit if it has no place to break. `hinted` usually gives better results for languages with long
statements.

## Groups

A group is a part of the output whose line breaks are decided together. If the whole group fits on
the rest of the line, none of its breaks are used. If it doesn't fit, the kind of group decides what
happens:

- In a **consistent** group, every break becomes a new line.
- In an **inconsistent** group, a new line starts only when the next item doesn't fit.

These are the modes of a light at a width of 45:

```text
group = consistent                     group = inconsistent

light Kitchen at level + 5 with        light Kitchen at level + 5 with flashing,
  flashing,                              dimmed;
  dimmed;
```

A break belongs to the innermost group around it.

Every node is a consistent group unless you change it. There are three exceptions:

- A node with `#[pretty(group = none)]` isn't a group. Its breaks belong to the group around it.
- With `breaks = any`, nodes inside a group that you added aren't groups of their own.
- With `breaks = hinted`, a node that is the first thing in a group that you added isn't a group
  of its own. The nodes inside it still are.

## Hints

Put these in `#[pretty(…)]`. You can combine them.

| Hint | Where | Effect |
|---|---|---|
| `group = consistent` | Node, variant, field | Makes a consistent group |
| `group = inconsistent` | Node, variant, field | Makes an inconsistent group |
| `group = none` | Node | Removes the group that the node has by default |
| `indent` | Node, variant, field | Indents new lines inside this part by one level |
| `break_before = soft` | Node, variant, field | Allows a line break before this part. If the line doesn't break, prints a space |
| `break_before = hard` | Node, variant, field | Always starts a new line before this part |
| `break_before = space` | Node, variant, field | Prints a space before this part, and never a line break |
| `break_after = …` | Node, variant, field | The same three choices, after this part |
| `separator = leading` | List field | If the list breaks, puts each separator at the start of the next line |
| `trailing_separator = always` | List field with `#[sep(…, trailing)]` | Prints the separator after the last item too |

A hint on a field also covers the tokens that its `#[tok(…)]` adds. A hint on an optional field or a
list has no effect if the value is missing or the list is empty.

If you combine hints on one part:

- `break_before` is inside both the group and the indentation. The new line that it starts is
  indented.
- `break_after` is inside the group, but outside the indentation.
- Without `group`, both belong to the group around the part.

Two breaks with no token between them count as one. A break at the very start of the output does
nothing.

## Example

The lighting grammar has one hint, on the list of modes:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:light}}
```

At a width of 60, the whole statement fits:

```text
light Kitchen at level + 5 with flashing, dimmed;
```

At a width of 40, it doesn't. The list is a consistent group, so every break in it is used,
including the one before the first item:

```text
light Kitchen at level + 5 with
  flashing,
  dimmed;
```

Other hints on the same field change the result at that width:

| Change | Result |
|---|---|
| Without `indent` | The items start at the left edge |
| `break_before = hard` | The list always starts on a new line, also at a width of 60 |
| `separator = leading` | The second item is printed as `, dimmed` on its own line |

## Spaces around tokens

`spacing` on a token in `tokens!` controls the space before and after it.
[Fixed tokens](tokens.md#fixed-tokens) lists the values. In addition:

- `spacing = around` on a keyword adds a space even before an opening bracket, as in `IN (`.
- There is never a space after an opening bracket or after a token with `spacing = tight`.

See also [Control line breaks](../how-to/line-breaks.md) and
[Comments in printed output](pretty-comments.md).
