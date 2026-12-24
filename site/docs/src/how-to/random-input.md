# Test with random input

Recursa can create random trees. A useful test is to print each tree and check that the
result parses.

1. Turn on the `arbitrary` feature of `recursa`.
2. Add `Arbitrary` to `derives(…)`.
3. Add the `arbitrary` crate to your dev dependencies.

```rust,ignore
{{#include ../../../../examples/lighting/tests/recipes.rs:samples}}
```

The test turns random bytes into a tree. You can also get the bytes from a fuzzer or a
property testing crate.

## Leave out some variants

- `#[omit(Arbitrary)]` on an enum variant means that it is never used in a random tree.
- `#[implausible]` marks a variant that parses but isn't a realistic example. It is left
  out only if you ask for realistic samples:

```rust,ignore
let script = recursa::SampleMode::Plausible.scope(|| Script::arbitrary(&mut input));
```
