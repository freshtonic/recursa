# Grammar settings

These go in the `grammar!` macro, separated by commas. Only `module` is required.

| Setting | Meaning |
|---|---|
| `module = crate::grammar` | The path of the module that contains the grammar |
| `keyword_matching = sensitive` | Whether keywords match in one case only (`sensitive`) or in any case (`ascii_insensitive`). The default is `sensitive` |
| `derives(…)` | [Traits](../guide/traits.md) to generate for every node |
| `pretty(…)` | [Defaults](pretty-layout.md) for the pretty-printer |
| `diagrams` | Draws a [railroad diagram](../how-to/diagrams.md) of each node in `cargo doc` |
| `spans = …` | Whether a parse records source positions: `off`, `optional` or `mandatory`. The default is `optional`. See [spans](#spans) |
| `entry_points(…)` | The nodes that get parse methods |
| `arena_ast` | Stores lists and boxes in an arena |
| `configurations(…)` | The [versions](configurations.md) of your language |
| `framing(…)` | How to [split a document](framing.md) into parts |
| `facade = path` | The path of the `recursa` crate, if you re-export it from another crate |

## spans

A parse records source positions only if the `spans` [Cargo feature](features.md) is on. Without the
feature, this setting has no effect and no parse records positions.

With the feature:

| Setting | `parse` and `parse_spanned` | `parse_without_spans` |
|---|---|---|
| `off` | No positions | No positions |
| `optional` | Positions | No positions |
| `mandatory` | Positions | No positions |

Use `mandatory` for a grammar that needs positions, for example for [document framing](framing.md).
Errors always have a position, whatever you choose.

## entry_points

By default, every node has the methods `parse`, `parse_spanned` and
`parse_without_spans`. If you parse only a few types directly, list them:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    entry_points(Statement, Expr),
}
```

The other nodes are still parsed as part of these. They keep their other traits, but have
no parse methods of their own. This makes the generated code and the tables smaller, which
matters for large grammars. In pgtk's SQL grammar, with about 1,700 nodes, it reduced the
compile time of the grammar crate by about a third.

## arena_ast

By default, lists are stored in `Vec` and boxes in `Box`. With `arena_ast`, Recursa
allocates them together in an arena instead:

| Declaration | Default | With `arena_ast` |
|---|---|---|
| `boxed!(T)` | `Box<T>` | `ArenaBox<'input, T>` |
| `zero_or_many!(T)` | `Vec<T>` | `ArenaVec<'input, T>` |
| `one_or_many!(T)` | `Vec1<T>` | `ArenaVec1<'input, T>` |

Your declarations don't change. A parse returns an `ArenaParsed` value instead of a
`Parsed` value. Use its `ast()` method to read the tree. See
[Store a tree in an arena](../how-to/arena.md).
