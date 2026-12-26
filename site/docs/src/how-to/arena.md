# Store a tree in an arena

By default, each list and box in a tree is allocated separately. With `arena_ast`, they are
stored together in one block of memory, which is freed all at once.

This page uses its own
[small example](https://github.com/freshtonic/recursa/tree/main/examples/arena).

Add the setting to the grammar:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    arena_ast,
}
```

The declarations of your nodes don't change:

```rust,ignore
{{#include ../../../../examples/arena/src/grammar.rs:node}}
```

## Read the tree

A parse returns an `ArenaParsed` value, which owns the arena. Call `ast()` to borrow the tree:

```rust,ignore
{{#include ../../../../examples/arena/src/lib.rs:read}}
```

## What is different

- There is no `into_ast()`. The tree borrows from the arena, so it can't be taken out. Keep the
  `ArenaParsed` value for as long as you use the tree.
- The tree is read-only, because `ast()` returns a shared reference.
- The generated types use `ArenaBox`, `ArenaVec` and `ArenaVec1`.
  [Grammar settings](../reference/grammar-settings.md#arena_ast) shows which type replaces which.
