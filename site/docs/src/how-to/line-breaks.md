# Control line breaks

Add `#[pretty(…)]` to a field, a variant or a type. The lighting grammar has it on the list of
modes:

```rust,ignore
#[sep(COMMA)]
#[pretty(group = consistent, indent, break_before = soft)]
pub modes: one_or_many!(Mode),
```

- `group = consistent` prints the list on one line if it fits. Otherwise, every item goes on
  its own line.
- `indent` indents the new lines by one level.
- `break_before = soft` allows a line break before the first item.

With a line width of 40, a light with two modes prints like this:

```text
light Kitchen at level + 5 with
  flashing,
  dimmed;
```

By default, a line can break between any two tokens. To break only between list items,
inside brackets and where you added a hint, set `breaks = hinted` on the grammar:

```rust,ignore
pretty(max_width = 60, indent = 2, breaks = hinted),
```

All the other options are in [Pretty-printing layout](../reference/pretty-layout.md).
