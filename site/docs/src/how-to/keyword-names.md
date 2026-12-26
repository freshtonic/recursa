# Use a keyword as a name

By default, a keyword can't be a name. If `twice` is a keyword, a light can't be called
`twice`. To allow it, put your keywords in categories and say which ones a name accepts.

This page uses its own
[small example](https://github.com/freshtonic/recursa/tree/main/examples/keyword-names).

## 1. Group the keywords

```rust,ignore
{{#include ../../../../examples/keyword-names/src/grammar.rs:sets}}
```

- `categories` declares the groups. Here, a reserved keyword can never be a name.
- `in` puts a keyword in a group.
- `admissions` gives a name to a set of keywords. `LightName` contains every unreserved keyword.

## 2. Use the set in a name

```rust,ignore
{{#include ../../../../examples/keyword-names/src/grammar.rs:name}}
```

| Source | Result |
|---|---|
| `light twice at 40` | A light called `twice` |
| `light Hall at 40` | A light called `Hall` |
| `light at at 40` | A syntax error, because `at` is reserved |

Different parts of a grammar can accept different sets. Declare another admission and use it in
another node.

If the parser can't tell whether a word is a keyword or a name at some point, the build reports a
[conflict](conflicts.md). Take that keyword out of the set.

[Keywords as names](../reference/keyword-sets.md) describes flags and how to combine sets.
