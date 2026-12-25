# Test with random input

Recursa can create random trees. A useful test is to print each tree, parse the result and
check that you get the same tree.

1. Turn on the `arbitrary` feature of `recursa`.
2. Add `Arbitrary` to `derives(…)`.
3. To compare the trees, also add `Clone`, `Debug` and `PartialEq`.
4. Add the `arbitrary` crate to your dev dependencies.

```rust,ignore
{{#include ../../../../examples/lighting/tests/recipes.rs:samples}}
```

If your grammar has operators, declare its parentheses with
[`#[group(…)]`](../reference/precedence.md#parentheses). With a variant for them, a printed tree
can parse to a tree with more of those variants.

The test turns random bytes into a tree. You can also get the bytes from a fuzzer or a
property testing crate.

## Leave out some variants

- `#[omit(Arbitrary)]` on an enum variant means that it is never used in a random tree.
- `#[implausible]` marks a variant that parses but isn't a realistic example. It is left
  out only if you ask for realistic samples:

```rust,ignore
let script = recursa::SampleMode::Plausible.scope(|| Script::arbitrary(&mut input));
```
