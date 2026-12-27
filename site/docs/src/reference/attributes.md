# Attributes

These attributes go on nodes, enum variants and fields inside `ast_node!`.

## Tokens

| Attribute | Meaning |
|---|---|
| `#[tok(A, this, B)]` | The value must have token `A` before it and `B` after it |
| `#[tok(A, this_each)]` | On a list, puts the tokens around every item |
| `#[tok(this, optional(A))]` | Accepts a token and discards it |
| `#[presence(A)]` | On a `bool` field, records whether the token was there |
| `#[sep(A)]` | On a list, sets the token between items |
| `#[sep(A, trailing)]` | Also allows the token after the last item |
| `#[lex(pattern = "…")]` | Declares a token by its pattern. Can also have `priority = N` and `admits(…)` |
| `#[lex(matcher)]` | Uses the [matcher](matchers.md) with the same name as the field's type |

`this` stands for the value. On a struct or a variant, that is all of its fields. On a
field, it is that field.

`optional(…)` and `#[presence(…)]` can list several tokens. The input must have all of them
or none of them.

### `tok` and `sep`

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:light}}
```

```text
{{#include ../../../../examples/lighting/trees.txt:light}}
```

With `#[tok(WITH, this_each)]` on the list, the input would be `with steady, with dimmed`. With
`#[sep(COMMA, trailing)]`, both `steady, dimmed` and `steady, dimmed,` are accepted.

### `optional` and `presence`

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:optional}}
```

```text
{{#include ../../../../examples/lighting/trees.txt:announce}}
```

`please` leaves no trace in the tree. Without `twice`, the field is `false`.

## Parsing

| Attribute | Meaning |
|---|---|
| `#[parse(prec = NAME)]` | Uses a [precedence level](precedence.md) for this rule |
| `#[parse(lr_conflict(…))]` | Settles one [conflict](conflicts.md) |
| `#[group(OPEN, this, CLOSE)]` on an enum | Allows [parentheses around a value](precedence.md#parentheses), and leaves them out of the tree |
| `#[restricts(Base)]` | Declares a [restricted expression](precedence.md#restricted-expressions) |
| `#[reject(…)]` | Adds a [rejection rule](rejections.md) |
| `#[classify(…)]` | Tells rejection rules [how to read a name](rejections.md#rules-about-text) |
| `#[validate(path)]` | Calls a [validation function](validation.md) |

## Generated code

| Attribute | Meaning |
|---|---|
| `#[omit(Trait)]` | Doesn't generate this trait for the type |
| `#[omit(Arbitrary)]` on a variant | Never uses the variant in random samples |
| `#[implausible]` on a variant | Leaves the variant out of [realistic samples](../how-to/random-input.md#leave-out-some-variants) |
| `#[node(derive(Trait))]` | Also generates this trait for the type |
| `#[pretty(…)]` | Adds a [layout hint](pretty-layout.md#hints) |

## Language versions

| Attribute | Meaning |
|---|---|
| `#[config(since = NAME)]` | Exists from this [version](configurations.md) |
| `#[config(before = NAME)]` | Exists before this version |
| `#[config_attr(since = NAME, …)]` | Applies other attributes from this version |
