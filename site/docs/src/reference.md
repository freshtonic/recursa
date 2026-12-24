# Reference

For when you know what you want and would like it without the train jokes.

This page lists the parts and links to the detail. The API itself is on docs.rs:
[`recursa`](https://docs.rs/recursa/latest/recursa/) for your program, and
[`recursa-codegen`](https://docs.rs/recursa-codegen/latest/recursa_codegen/) for your build
script.

## Macros

| Macro | How many | What it declares |
|---|---|---|
| `grammar!` | One | Settings for the whole grammar |
| `tokens!` | One | Fixed tokens, gaps, matchers and precedence |
| `ast_node!` | Any number | Structs and enums, one or more in each |

All three go in the module that you pass to `recursa_codegen::generate`.

## Grammar settings

| Setting | Meaning |
|---|---|
| `module = crate::grammar` | The path of this module |
| `keyword_matching = sensitive` | Or `ascii_insensitive` |
| `derives(…)` | [Traits](guide-tree.md#choose-your-extras) for every node |
| `pretty(max_width = 88, indent = 2, breaks = any)` | [Printer defaults](https://github.com/freshtonic/recursa/blob/main/docs/pretty-layout.md#grammar-settings). `breaks` can also be `hinted` |
| `diagrams` | Draw railroad diagrams in `cargo doc` |
| `arena_ast` | Put lists and boxes in an arena |
| `entry_points(A, B)` | Give only these nodes parse methods, for smaller tables |
| `spans = optional` | Or `off` or `mandatory`: whether a parse records positions |
| `configurations(…)` | [Versions of the language](https://github.com/freshtonic/recursa/blob/main/docs/configuration-requirements.md) |
| `framing(…)` | [Split a document](https://github.com/freshtonic/recursa/blob/main/docs/document-framing.md) into parts before parsing |
| `facade = path` | Where to find `recursa`, if you re-export it |

## Sections of `tokens!`

| Section | Holds |
|---|---|
| `keywords` | Fixed words. Follows `keyword_matching` |
| `punctuation` | Fixed marks |
| `ignore` | Gaps to throw away |
| `trivia` | Gaps to keep, with `#[comment(line)]` or `#[comment(block)]` on comments |
| `matchers` | Tokens that need a [matcher](guide-words.md#when-a-pattern-isnt-enough) |
| `literals`, `lexer_tokens` | Patterns declared here and not on a field |
| `precedence` | `left`, `right` and `nonassoc` levels |
| `lookahead` | [Filters](https://github.com/freshtonic/recursa/blob/main/docs/table-driven-parsing.md#lookahead-filters) for words that depend on the next word |
| `categories`, `flags`, `admissions` | Sets of keywords, and where each set may be used as a name |

## Attributes

On nodes, variants and fields:

| Attribute | Meaning |
|---|---|
| `#[tok(A, this, B)]` | Fixed tokens around the value |
| `#[tok(A, this_each)]` | The same, around every item of a list |
| `#[tok(this, optional(A))]` | A token to accept and forget |
| `#[presence(A)]` | Sets a `bool` to whether the token was there |
| `#[sep(A)]` | Goes between the items of a list |
| `#[sep(A, trailing)]` | The same, and allows one at the end |
| `#[lex(pattern = "…")]` | Declares a token by its pattern. Also takes `priority` and `admits(…)` |
| `#[lex(matcher)]` | Uses the matcher with the same name as the field's type |
| `#[parse(prec = NAME)]` | Uses a level from the precedence table |
| `#[parse(lr_conflict(…))]` | Settles [one named conflict](https://github.com/freshtonic/recursa/blob/main/recursa/README.md#declared-build-configurations) |
| `#[pretty(…)]` | [Layout hints](https://github.com/freshtonic/recursa/blob/main/docs/pretty-layout.md#hints) |
| `#[reject(…)]`, `#[classify(…)]` | [Rules](https://github.com/freshtonic/recursa/blob/main/docs/declared-rejections.md) that refuse a value |
| `#[omit(Trait)]` | Leaves out a trait from `derives(…)` |
| `#[node(derive(Trait))]` | Adds a trait to one node |
| `#[config(since = v2)]` | Exists only from that configuration. Also takes `before` |
| `#[implausible]` | Leaves a variant out of `SampleMode::Plausible` samples |

Doc comments, `#[cfg]`, `#[cfg_attr]` and ordinary `#[derive]` work as they do elsewhere.

## Field types

`T`, `Option<T>`, `boxed!(T)`, `zero_or_many!(T)`, `one_or_many!(T)` and
`Option<one_or_many!(T)>`. [Shapes](guide-shapes.md#maybe-some-several) says what each one
turns into. You can't put a list directly inside a list, and you don't write lifetimes.
[Node declarations](https://github.com/freshtonic/recursa/blob/main/docs/ast-node-declarations.md)
has every rule.

## Cargo features

None is on by default.

| Feature | `recursa` | `recursa-codegen` | For |
|---|---|---|---|
| `spans` | yes | yes | Positions in `Parsed` |
| `diagrams` | yes | yes | Railroad diagrams |
| `explorer` | yes | yes | The [local Explorer](https://github.com/freshtonic/recursa/blob/main/recursa-explorer/README.md) and document framing |
| `arbitrary` | yes | | `Arbitrary` in `derives(…)` |
| `serde` | yes | | `Serialize` and `Deserialize` in `derives(…)` |

Where both columns say yes, turn it on in both.

## Errors

A build error has a code, such as `RCA3152`, the place in your grammar, and usually a
remedy. A lexer error has a code too, from `diagnostic_code()`. Codes don't change when the
wording does, so search for the code.

The ones you are likely to meet first:

| Code | What it is telling you |
|---|---|
| `RCA0400` | [Two ways to go on](how-do-i.md#settle-a-conflict) with the same next token |
| `RCA0401` | Two rules finish at the same place, and nothing says which one it was |
| `RCA3152` | `this` on a list, where it [could mean two things](guide-shapes.md#one-trap-clearly-signposted) |

## Longer reading

- [Grammar guide](https://github.com/freshtonic/recursa/blob/main/recursa/README.md): most declaration forms, in detail
- [Parser design](https://github.com/freshtonic/recursa/blob/main/docs/table-driven-parsing.md)
- [Declared precedence](https://github.com/freshtonic/recursa/blob/main/docs/declared-precedence.md)
- [Decision records](https://github.com/freshtonic/recursa/tree/main/docs/adr)
- [Vocabulary](https://github.com/freshtonic/recursa/blob/main/CONTEXT.md)
