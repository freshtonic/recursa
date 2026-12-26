# Parsed values

## Parse methods

Every node type has these methods:

| Method | Result |
|---|---|
| `parse`, `parse_spanned` | A `Parsed<T>` with source positions, if the `spans` feature is on |
| `parse_without_spans` | A `Parsed<T>` without source positions |

Turn on the [`spans` feature](../reference/features.md) for both crates if you need positions. The
[`spans` setting](../reference/grammar-settings.md#spans) can turn them off again for one grammar.

To generate these methods for only some types, use
[`entry_points`](../reference/grammar-settings.md#entry_points).

## Keep the positions, or take the tree

A `Parsed<T>` holds your tree together with the source positions and comments. Keep it for as long
as you need them, for example to print the source again. `into_ast()` discards them and returns the
tree alone.

You can't change a tree while it is inside a `Parsed`, because its positions would then be wrong.
Call `into_ast()` first.

Token text is borrowed from the source, so the source must live as long as the tree.

## Find where a node came from

`root()` returns a view of the tree. A view pairs a node with its place in the source. It
has a method for each named field, and a `span()` method:

```rust,ignore
use recursa::HasSpan;

let parsed = grammar::Script::parse_spanned(&mut input)?;
let root = parsed.root();
let span = root.span();
```

`span()` returns `None` if the parse didn't record positions.

Views are small and can be copied. `node_value()` returns the node itself. `node_id()` returns an
identifier for this place in the tree, which you can use as a key for your own data about a node.

When you `match` on `node_value()`, you get plain references to the children. If the grammar is
generated with the `explorer` [feature](../reference/features.md), `child_view()` turns such a
reference back into a view:

```rust,ignore
fn walk(expr: View<'_, Expr<'_>>) {
    match expr.node_value() {
        Expr::Not(inner) => walk(expr.child_view(&**inner).expect("a child of expr")),
        _ => {}
    }
}
```
