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

## Draw the diagrams with your own tool

`cargo doc` names each box after its Rust type. To draw the diagrams for readers who don't use the
Rust types, call `recursa_codegen::diagram_plan` from a tool of your own. It gives the same
diagrams as data, and `recursa_codegen::diagrams::render_svg` draws one.

Put the text that the tool needs on the types, with `#[meta(…)]`:

```rust,ignore
#[meta(name = "Select statement", description = "Reads rows from tables.")]
pub struct SelectStmt {
    // …
}
```

Choose any keys. Each value is a string. Recursa copies the entries into
`NodeDiagramPlan::metadata` and gives them no meaning. `#[meta(…)]` goes on the type, not on a
variant or a field.
