# Ignore upper and lower case

Set `keyword_matching` on the grammar:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = ascii_insensitive,
}
```

`LIGHT`, `light` and `Light` are now the same keyword.

The setting applies to every keyword and covers ASCII letters only. It doesn't change
names: `Kitchen` and `kitchen` are still different.

It also affects printing. A tree that you built or changed is printed with its keywords in
capitals. See [How keywords are printed](../guide/printing.md#how-keywords-are-printed).
