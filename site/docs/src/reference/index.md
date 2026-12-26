# Reference overview

This part of the documentation covers what you write in a grammar module. The Rust API is on
docs.rs: [`recursa`](https://docs.rs/recursa) and
[`recursa-codegen`](https://docs.rs/recursa-codegen).

## The three macros

A grammar module contains:

| Macro | How many | What it declares |
|---|---|---|
| `grammar!` | One | [Settings](grammar-settings.md) for the whole grammar |
| `tokens!` | One | [Tokens](tokens.md), whitespace, comments and precedence |
| `ast_node!` | Any number | [Nodes](ast-node.md): one or more structs and enums in each |

Your build script passes the file that contains this module to
`recursa_codegen::generate`.

If you've seen an attribute in some code and want to know what it does, start with
[Attributes](attributes.md), which lists them all. For a build error, look up its code in
[Error codes](errors.md). The [glossary](glossary.md) explains words such as *reduce* and *trivia*.
