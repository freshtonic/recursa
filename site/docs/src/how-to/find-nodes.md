# Find every node of one type

Use a visitor. This one collects every name in a script:

```rust,ignore
{{#include ../../../../examples/lighting/src/lib.rs:visitor}}
```

The grammar needs `Visit` in `derives(…)`. In `dispatch`, write the type with its module and a
`'static` lifetime. [Visitors](../guide/visitors.md) explains the parts.
