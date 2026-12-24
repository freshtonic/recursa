# Refuse a bad combination

Some input has valid syntax but still makes no sense. In the lighting language, a light can
be `steady` or `flashing`, but not both. Add a rule to the enum:

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:reject}}
```

Every list of `Mode` now checks this rule during the parse. The error has your message and
the position of the second item:

```text
1:42: a light can't be steady and flashing at once
```

`message` and `cite` are required. Use `cite` to record where the rule comes from, such as
a section of a specification.

Recursa has other kinds of rule, for example "at most one of these". See
[Rejection rules](../reference/rejections.md). For a check that needs your own code, see
[Validation functions](../reference/validation.md).
