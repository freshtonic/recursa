# Rejection rules

A rejection rule refuses input that has valid syntax, with an error message that you write.

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:reject}}
```

## Arguments

Each `#[reject(…)]` has one test and a description of it:

| Argument | Required | Meaning |
|---|---|---|
| `message` | Yes | The error message |
| `cite` | Yes | Where the rule comes from, such as a section of a specification |
| `code` | No | Your own error code |
| `hint` | No | Advice on how to fix the input |

Recursa passes these on without interpreting them.

## Tests

| Test | On | What it refuses |
|---|---|---|
| `pair(A, B)` | An enum | A list that has both `A` and `B`, in either order. You can write several pairs in one rule |
| `once(A, B, …)` | An enum | A second item from this set, including a repeat of the same one |
| `variant(A)` | An enum | Every use of `A`. Its syntax is still part of the grammar |
| `one_of(A, "x", …)` | An enum or a struct | `A` if its text is one of these |
| `not_in(A, "x", …)` | An enum or a struct | `A` if its text is not one of these |

`pair` and `once` apply to every list of the enum. Items are checked in source order, and the
error points at the first item that breaks a rule. Repeating an item is allowed unless you use
`once`.

If an enum has several rules, they are tested in the order you wrote them. Put the most
specific one first.

## Rules about text

`one_of` and `not_in` compare text, so you must say where the text is and how to normalize
it. Use `#[classify(…)]`:

```rust,ignore
#[classify(
    Named.name,
    fold = crate::names::fold,
    text("path", Path),
    text("default", Default),
)]
#[reject(once(Path), message = "only one PATH is allowed", cite = "…")]
#[reject(not_in(Named, "path", "default"), message = "unknown option", cite = "…")]
pub enum ColumnOption {
    Path(Value),
    Default(Value),
    Named(NamedOption),
}
```

- `Named.name` is the field that holds the text: the `name` field of the variant `Named`.
- `fold` is your function. It normalizes the text, for example to lower case. Its type is
  `fn(&str) -> Option<impl AsRef<str>>`.
- `text("path", Path)` means that `Named` counts as `Path` if its text is `path`. The `once` rule
  then treats both in the same way.

On a struct, name one of its own fields:

```rust,ignore
#[classify(value, fold = crate::literal::precision_range)]
#[reject(one_of(value, "too_small"), message = "precision must be at least 1", cite = "…")]
pub struct Precision {
    pub value: IntegerLiteral,
}
```

## Names with more than one token

If a name is made of several tokens, put `#[classify(via(…))]` on its struct. It lists the
fields to read. `spell` is your function that joins their text:

```rust,ignore
#[classify(via(name, escape), spell = crate::names::spelling)]
pub struct EscapedName {
    pub name: QuotedName,
    pub escape: Option<EscapeClause>,
}
```

With only one field, write `#[classify(via = field)]` and leave out `spell`.

## Read the error

```rust,ignore
if let Err(error) = grammar::Script::parse_spanned(&mut input) {
    if let Some(rule) = error.rejection() {
        eprintln!("{} ({})", rule.message(), rule.citation());
    }
}
```

`code()` and `hint()` return the optional arguments. The error's kind is
`ParseErrorKind::DeclaredRejection`, and its own code is `RCA4105`.

## Rules for some versions only

Use [`#[config_attr(…)]`](configurations.md):

```rust,ignore
#[config_attr(since = v2, reject(pair(A, B), message = "…", cite = "…"))]
```

## Random samples

[Random trees](../how-to/random-input.md) never contain anything that a rejection rule
refuses.
