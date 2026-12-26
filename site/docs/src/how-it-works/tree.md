# The tree

## Declarations and generated types

In `ast_node!`, you write `zero_or_many!(T)` or `boxed!(T)`, and Recursa chooses the container.
You can therefore switch to [arena storage](../reference/grammar-settings.md#arena_ast) with one
setting.

## Borrowed text

Tokens refer to the source text and don't copy it, so the source must live as long as the tree.
The `'input` lifetime on the generated types comes from this.

## Positions

Source positions are kept beside the tree, in the `Parsed` value. Two trees with the same
content are therefore equal even if they came from different places in the source.

If you don't need positions, use `parse_without_spans`.
