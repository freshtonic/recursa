# Summary

[Introduction](index.md)

- [Key features](why.md)
- [Getting started](getting-started.md)
- [Compare parser tools](comparison.md)
- [Coming from yacc or bison](yacc.md)

# Guide

- [Guide overview](guide/index.md)
- [Fixed tokens](guide/tokens.md)
- [Tokens with text](guide/content-tokens.md)
- [Whitespace and comments](guide/whitespace.md)
- [Nodes](guide/nodes.md)
- [Lists, options and boxes](guide/lists.md)
- [Operators](guide/operators.md)
- [Design a precise AST](guide/precise-asts.md)
- [Parsed values](guide/parsed-values.md)
- [Generated traits](guide/traits.md)
- [Visitors](guide/visitors.md)
- [Pretty-printing](guide/printing.md)

# How do I…?

- [All how-to pages](how-to/index.md)
  - [Ignore upper and lower case](how-to/ignore-case.md)
  - [Allow comments](how-to/comments.md)
  - [Set operator precedence](how-to/precedence.md)
  - [Accept an optional word](how-to/optional-words.md)
  - [Use a keyword as a name](how-to/keyword-names.md)
  - [Refuse a bad combination](how-to/refuse-combinations.md)
  - [Write good error messages](how-to/error-messages.md)
  - [Format source and keep comments](how-to/format-source.md)
  - [Control line breaks](how-to/line-breaks.md)
  - [Find every node of one type](how-to/find-nodes.md)
  - [Change a tree](how-to/change-a-tree.md)
  - [Store a tree in an arena](how-to/arena.md)
  - [Test with random input](how-to/random-input.md)
  - [Draw railroad diagrams](how-to/diagrams.md)
  - [Fix a grammar conflict](how-to/conflicts.md)
  - [Support several language versions](how-to/language-versions.md)
  - [Explore a grammar in the browser](how-to/explorer.md)

# Reference

- [Reference overview](reference/index.md)
- [Grammar settings](reference/grammar-settings.md)
- [The tokens! macro](reference/tokens.md)
- [Matchers](reference/matchers.md)
- [Keywords as names](reference/keyword-sets.md)
- [The ast_node! macro](reference/ast-node.md)
- [Attributes](reference/attributes.md)
- [Precedence](reference/precedence.md)
- [Conflicts and lookahead](reference/conflicts.md)
- [Rejection rules](reference/rejections.md)
- [Validation functions](reference/validation.md)
- [Language versions](reference/configurations.md)
- [Pretty-printing layout](reference/pretty-layout.md)
- [Comments in printed output](reference/pretty-comments.md)
- [Document framing](reference/framing.md)
- [The local Explorer](reference/explorer.md)
- [Cargo features](reference/features.md)
- [Error codes](reference/errors.md)
- [Glossary](reference/glossary.md)

# How it works

- [How Recursa works](how-it-works/index.md)
- [The lexer](how-it-works/lexer.md)
- [The parser](how-it-works/parser.md)
- [The tree](how-it-works/tree.md)
- [Limitations](how-it-works/limitations.md)
- [Design decisions](how-it-works/decisions.md)

# Project

- [Who uses Recursa](projects.md)
- [Changelog](changelog.md)
  - [Changes to recursa](changelog/recursa.md)
  - [Changes to recursa-codegen](changelog/recursa-codegen.md)
