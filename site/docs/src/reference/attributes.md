# Attributes

These attributes go on nodes, enum variants and fields inside `ast_node!`.

## Tokens

| Attribute | Meaning |
|---|---|
| `#[token(A)]` | On a struct or variant without fields, the tokens that it matches |
| `#[prefix(A)]` | The value must have token `A` before it |
| `#[suffix(A)]` | The value must have token `A` after it |
| `#[prefix(always(A))]` | On an `Option` field, `A` must be there even without the value |
| `#[suffix(optional(A))]` | Accepts a token and discards it |
| `#[prefix_each(A)]`, `#[suffix_each(A)]` | On a list, puts the token before or after every item |
| `#[presence(A)]` | On a `bool` field, records whether the token was there |
| `#[sep(A)]` | On a list, sets the token between items |
| `#[sep(A, trailing)]` | Also allows the token after the last item |
| `#[lex(pattern = "…")]` | Declares a token by its pattern. Can also have `priority = N` and `admits(…)` |
| `#[lex(matcher)]` | Uses the [matcher](matchers.md) with the same name as the field's type |

Each of `#[token]`, `#[prefix]`, `#[suffix]` and the `_each` attributes can list several tokens, with
spaces between them, as in `#[prefix(ORDER BY)]`. On a struct or a variant, the tokens go around all of
its fields. On a field, they go around that field.

`optional(…)` and `#[presence(…)]` can also list several tokens with spaces between them. The input
must have all of them, in that order, or none of them.

### `prefix`, `suffix` and `sep`

```rust,ignore
{{#include ../../../../examples/lighting/src/grammar.rs:light}}
```

```text
{{#include ../../../../examples/lighting/trees.txt:light}}
```

With `#[prefix_each(WITH)]` on the list, the input would be `with steady, with dimmed`. With
`#[sep(COMMA, trailing)]`, both `steady, dimmed` and `steady, dimmed,` are accepted.

### `always`

On an `Option` field, a token in `#[prefix]` or `#[suffix]` is there only when the value is. A token in
`always(…)` is there in either case. One attribute can have both kinds: `always(…)` comes first in a
`#[prefix]` and last in a `#[suffix]`, because its tokens are the furthest from the value.

A token in `always(…)` isn't part of the field, so a [`#[pretty]` hint](pretty-layout.md#hints) on the
field doesn't cover it, and the node's [view](../guide/parsed-values.md) has a method for its position. On a
field that is always there, that is the only difference that `always(…)` makes.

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
| `#[group(prefix(OPEN), suffix(CLOSE))]` on an enum | Allows [parentheses around a value](precedence.md#parentheses), and leaves them out of the tree |
| `#[restricts(Base)]` | Declares a [restricted expression](precedence.md#restricted-expressions) |
| `#[reject(…)]` | Adds a [rejection rule](rejections.md) |
| `#[refused(syntax(…), …)]` on an enum | Refuses [a form that the type can't hold](rejections.md#refuse-syntax-without-a-variant) |
| `#[classify(…)]` | Tells rejection rules [how to read a name](rejections.md#rules-about-text) |
| `#[validate(path)]` | Calls a [validation function](validation.md) |

## Generated code

| Attribute | Meaning |
|---|---|
| `#[omit(Trait)]` | Doesn't generate this trait for the type |
| `#[omit(Arbitrary)]` or `#[omit(Plausible)]` on a variant | Never uses the variant in random samples |
| `#[implausible]` on a variant | Leaves the variant out of [realistic samples](../how-to/random-input.md#leave-out-some-variants) |
| `#[plausible(when = condition)]` on a variant | Uses the variant in a sample only if the [context](../how-to/random-input.md#samples-that-make-sense) allows it |
| `#[plausible(with = function)]` on a field | Creates the field of a sample with your own function |
| `#[node(omit(Plausible))]` on a token field | Lets you write the `Plausible` implementation of the token |
| `#[node(derive(Trait))]` | Also generates this trait for the type |
| `#[meta(key = "value", …)]` on a type | Gives [text to your own tools](../how-to/diagrams.md#draw-the-diagrams-with-your-own-tool) |
| `#[pretty(…)]` | Adds a [layout hint](pretty-layout.md#hints) |

## Language versions

| Attribute | Meaning |
|---|---|
| `#[config(since = NAME)]` | Exists from this [version](configurations.md) |
| `#[config(before = NAME)]` | Exists before this version |
| `#[config_attr(since = NAME, …)]` | Applies other attributes from this version |
