# Draw railroad diagrams

Turn on the `diagrams` feature for both crates:

```console
cargo add recursa --features diagrams
cargo add --build recursa-codegen --features diagrams
```

Add `diagrams` to the grammar:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    diagrams,
}
```

Then build the documentation:

```console
cargo doc --open
```

Every node's page now has a diagram. If your grammar module is private, add
`--document-private-items`. Normal builds don't draw the diagrams.
