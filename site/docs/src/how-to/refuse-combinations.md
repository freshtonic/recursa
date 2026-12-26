# Refuse a bad combination

In the lighting language, a light can be `steady` or `flashing`, but not both. The syntax alone
allows `with steady, flashing`, so add a rule to the enum:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:reject}}
```

The parser now checks every list of `Mode`. The error has your message and the position of the
second item:

```text
1:42: a light can't be steady and flashing at once
```

`message` and `cite` are required. Use `cite` to record where the rule comes from, such as
a section of a specification.

There are other [kinds of rule](../reference/rejections.md#tests), for example "at most one of
these". If none of them fits, write the check as a
[validation function](../reference/validation.md).
