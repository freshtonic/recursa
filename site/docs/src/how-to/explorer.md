# Explore a grammar in the browser

The [Explorer](../reference/explorer.md) is a local web page for trying out a grammar. You type
some source, and it shows the tree or the errors.

1. Turn on the `explorer` feature for both `recursa` and `recursa-codegen`.
2. Add the `recursa-explorer` crate.
3. Write a small program that starts it with your top-level node:

```rust,ignore
fn main() -> Result<(), recursa_explorer::RunError> {
    recursa_explorer::run(grammar::Script::explorer())
}
```

The program opens your browser. Choose **Stop Explorer** on the page to end it.

To try it with a JSON grammar first, run this in a copy of the Recursa repository:

```console
cargo run -p recursa-explorer --example json
```
