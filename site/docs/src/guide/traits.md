# Generated traits

By default, Recursa generates only the parser for your types. List any other traits in
`derives(…)`:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:grammar}}
```

| Trait | What it does | Cargo feature |
|---|---|---|
| `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` | The same as in standard Rust | |
| `Pretty` | Prints a tree as source text | |
| `Visit`, `VisitMut` | Walks a tree | |
| `Arbitrary` | Creates random trees for tests | `arbitrary` |
| `Serialize`, `Deserialize` | Serde support | `serde` |
| `Requires` | Reports which language version a value needs | |

## Change the traits of one type

- `#[omit(Clone)]` leaves out a trait, for example because you want to write your own
  implementation.
- `#[node(derive(Clone))]` adds a generated trait.
- An ordinary `#[derive(…)]` works for traits from other crates.

It is an error to request the same trait twice for one type.

Next: [Visitors](visitors.md)
