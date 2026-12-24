# Reference overview

The Rust API is on docs.rs: [`recursa`](https://docs.rs/recursa) and
[`recursa-codegen`](https://docs.rs/recursa-codegen). These pages cover the grammar
language.

## The three macros

A grammar module contains:

| Macro | How many | What it declares |
|---|---|---|
| `grammar!` | One | [Settings](grammar-settings.md) for the whole grammar |
| `tokens!` | One | [Tokens](tokens.md), whitespace, comments and precedence |
| `ast_node!` | Any number | [Nodes](ast-node.md): one or more structs and enums in each |

Your build script passes the file that contains this module to
`recursa_codegen::generate`.

## What is on each page

**Writing a grammar**

- [Attributes](attributes.md) that go on nodes, variants and fields
- [Matchers](matchers.md) for text that a regular expression can't match
- [Keywords as names](keyword-sets.md), for keywords that aren't reserved
- [Precedence](precedence.md)
- [Conflicts and lookahead](conflicts.md)
- [Rejection rules](rejections.md) and [validation functions](validation.md)
- [Language versions](configurations.md)

**Output**

- [Pretty-printing layout](pretty-layout.md)
- [Comments in printed output](pretty-comments.md)

**Tools and larger documents**

- [Document framing](framing.md)
- [The local Explorer](explorer.md)

**Lists**

- [Cargo features](features.md)
- [Error codes](errors.md)
- [Glossary](glossary.md)
