# Ignore upper and lower case

Set `keyword_matching` on the grammar:

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    keyword_matching = ascii_insensitive,
}
```

`LIGHT`, `light` and `Light` are now the same keyword.

The setting applies to every keyword, but only to ASCII letters. Names aren't affected, so
`Kitchen` and `kitchen` are still different.

A tree that you built or changed is now
[printed with its keywords in capitals](../guide/printing.md#how-keywords-are-printed).
