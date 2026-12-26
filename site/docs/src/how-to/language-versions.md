# Support several language versions

List the versions on the grammar, oldest first, with a Cargo feature for each one after the first.
Then mark what each version added. This example isn't part of the lighting grammar:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    configurations(v1, v2 = feature("since-v2")),
    derives(Requires),
}

recursa::ast_node! {
    pub enum Filter {
        Plain(PlainFilter),
        #[config(since = v2)]
        Nearby(NearbyFilter),
    }
}
```

Without the `since-v2` feature, the parser doesn't accept `Nearby`.

With `Requires`, you can ask for the oldest version that accepts a parsed value:

```rust,ignore
let needed = parsed.minimum_requirement();
```

You can also mark syntax that was [removed or became optional](../reference/configurations.md) in a
later version.
