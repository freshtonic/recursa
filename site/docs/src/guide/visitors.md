# Visitors

A visitor finds every node of a type, at any depth. This one collects every name in a script. It
needs `Visit` in `derives(…)`.

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:visitor}}
```

- `dispatch` lists the types that you want to see. Write a `Visitor` implementation for
  each one. All other types are walked through automatically.
- `enter` runs before the children of a node, and `exit` runs after them.
- `error` is the type of error that your visitor can return. This one has no errors, so it
  uses `()`.
- To stop early, return `ControlFlow::Break`.

Write each type in `dispatch` with its module, as in `grammar::Name<'static>`. The macro
uses that path to find the generated code.

To [change nodes](../how-to/change-a-tree.md), use `VisitMut` and `VisitorMut`.
