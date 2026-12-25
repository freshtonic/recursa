# The tree

## Declarations and generated types

What you write in `ast_node!` is a description of a type, not the type itself. You say
`zero_or_many!(T)` or `boxed!(T)`, and Recursa chooses the container. This is why you can switch
to [arena storage](../reference/grammar-settings.md#arena_ast) with one setting.

## Borrowed text

Tokens refer to the source text and don't copy it. This saves time and memory, but the source
must live as long as the tree. Generated types show this with an `'input` lifetime.

## Positions

Source positions aren't stored in your nodes. They are kept beside the tree, in the `Parsed`
value. Your types stay simple, and you can compare two trees without comparing where they came
from.

If you don't need positions, use `parse_without_spans`.
