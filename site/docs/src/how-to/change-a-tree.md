# Change a tree

Use a mutable visitor. This one renames a light:

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:visitor_mut}}
```

The grammar needs `VisitMut` in `derives(…)`. To create a new token, call its `new` function.

Take the tree out of its `Parsed` value before you change it. To print it afterwards, put it
in a new one:

```rust,ignore
let mut script = parsed.into_ast();
rename(&mut script, "Kitchen", "Pantry");
let source = Parsed::synthetic(script).render();
```

The new source has no comments, because they belonged to positions in the old source. In a grammar
that ignores case, its
[keywords are in capitals](../guide/printing.md#how-keywords-are-printed) too, as in
`LIGHT Pantry AT level + 5`.
