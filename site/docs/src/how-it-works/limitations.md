# Limitations

The two that matter most are the parser's lookahead and its handling of errors.

Recursa's parser decides what to do from the next token only. If your grammar needs to look
further ahead, you must restructure it before Recursa accepts it, or use one of the
[tools for conflicts](../reference/conflicts.md).

There is no error recovery. Invalid input gives you an error and no tree, so Recursa isn't a
good fit for an editor that needs a tree while the user is typing.

Some smaller limits:

- You can't write a lexer function in Rust. A token that isn't fixed text, a regular expression
  or one of the [matchers](../reference/matchers.md) needs
  [your own lexer](lexer.md#using-your-own-lexer).
- Token text is borrowed from the source, so the source must live as long as the tree.
- You need Rust 1.88 or newer.

Recursa is still in active development, and minor versions have removed features. Read the
[changelog](../changelog.md) before you upgrade.
