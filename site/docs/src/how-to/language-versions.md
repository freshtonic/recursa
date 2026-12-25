# Support several language versions

List the versions on the grammar, oldest first. Each version after the first has a Cargo
feature. Then mark what each version added. This example isn't part of the lighting
grammar:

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

[Language versions](../reference/configurations.md) covers the rest, including syntax that
changed or was removed.
