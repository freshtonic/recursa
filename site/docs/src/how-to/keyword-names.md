# Use a keyword as a name

By default, a keyword can't be a name. If `twice` is a keyword, a light can't be called
`twice`. To allow it, put your keywords in categories and say which ones a name accepts.

The code on this page comes from the
[keyword-names example](https://github.com/freshtonic/recursa/tree/main/examples/keyword-names).

## 1. Group the keywords

```rust,ignore
{{#include ../../../../examples/keyword-names/src/grammar.rs:sets}}
```

`categories` declares the groups, and `in` puts a keyword in one of them. `admissions` then gives a
name to a set of keywords. `LightName` contains every unreserved keyword, so a reserved keyword can
never be the name of a light.

## 2. Use the set in a name

```rust,ignore
{{#include ../../../../examples/keyword-names/src/grammar.rs:name}}
```

| Source | Result |
|---|---|
| `light twice at 40` | A light called `twice` |
| `light Hall at 40` | A light called `Hall` |
| `light at at 40` | A syntax error, because `at` is reserved |

To accept a different set in another part of the grammar, declare another admission and use it in
that node. Sets can also be [combined](../reference/keyword-sets.md).

If the parser can't tell whether a word is a keyword or a name at some point, the build reports a
[conflict](conflicts.md). Take that keyword out of the set.
