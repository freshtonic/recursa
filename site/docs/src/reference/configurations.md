# Language versions

A grammar can cover several versions of one language. Cargo features decide which version a
build accepts, and you can ask a parsed tree which version it needs.

## List the versions

```rust,ignore
recursa::grammar! {
    module = crate::grammar,
    configurations(
        v1,
        v2 = feature("since-v2"),
        v3 = feature("since-v3"),
    ),
    derives(Requires),
}
```

- Write the oldest version first. It has no feature, because every build accepts it.
- Every later version needs all the versions before it. If you turn on `since-v3` without
  `since-v2`, the build fails with `RCA1017`.
- The build's version is the latest one that is turned on.

Recursa generates a `Configuration` enum in your module. `Configuration::ALL` lists the
versions and `Configuration::BUILD` is the version of this build. `name()` returns the name of a
version. `id()` returns the identifier that the methods below use, and `from_id()` turns it back
into a `Configuration`.

## Mark what changed

| Attribute | Meaning |
|---|---|
| `#[config(since = v2)]` | Exists from `v2` |
| `#[config(before = v3)]` | Exists before `v3` |
| `#[config(since = v2, before = v3)]` | Exists only in between |
| `#[config_attr(since = v2, …)]` | Applies other attributes from `v2` |

`#[config]` can go on:

- a struct, enum, field or variant in `ast_node!`
- a keyword, matcher, literal, lexer token or lookahead entry in `tokens!`
- a name in `precedence`

It is an error to use it in a grammar without `configurations(…)`.

Use `#[config_attr]` when only an attribute changes between versions, such as a `#[prefix(…)]` or a
[`lr_conflict`](conflicts.md#choose-the-winner):

```rust,ignore
#[config_attr(
    since = v2,
    parse(lr_conflict(action = reduce, against = SelectClause::Json, lookahead = { RPAREN }, expect = 1))
)]
```

## Explain a requirement

You can add a message for users of older versions. All of these are optional:

```rust,ignore
#[config(
    since = v2,
    code = "42601",
    message = "subquery in FROM must have an alias",
    hint = "For example, FROM (SELECT ...) AS foo.",
    cite = "Language manual, section 7",
)]
```

## Syntax that became optional

PostgreSQL 16 made the alias of a subquery in `FROM` optional, so a query without one needs
version 16. To describe a change like this, declare the field twice, and add `on = absent` to the
new form:

```rust,ignore
#[config(since = v2, on = absent, message = "subquery in FROM must have an alias")]
pub alias: Option<Alias>,
#[config(before = v2)]
pub alias: Alias,
```

`on = absent` works on an `Option` field, a list field and a `#[presence(…)]` field.

## Ask what a value needs

With `Requires` in `derives(…)`, a `Parsed` or `ArenaParsed` value has two methods:

```rust,ignore
// The oldest version that accepts this value.
let needed = parsed.minimum_requirement();

// The first thing in the source that v1 doesn't accept.
let problem = parsed.requirement_above(grammar::Configuration::V1.id());
```

Each returns an `Option<Requirement>`, with the version, your message and the position in the
source. If you call the same methods on a tree without its `Parsed` value, there is no
position.

`#[config]` on an entry in `tokens!` isn't reported by these methods. Put it on the node, variant
or field that uses the token as well.

You can also use `#[cfg(…)]` in the same grammar, but these methods can't report it, because
Recursa doesn't remember its condition.
