# Limitations

**One token of lookahead.** Some grammars must be restructured before Recursa accepts them. See
[The parser](parser.md#one-token-of-lookahead).

**No error recovery.** Invalid input gives you an error and no tree. If you are building an
editor that needs a tree while the user is typing, Recursa isn't a good fit today.

**No custom lexer code.** If a token isn't fixed text, a regular expression or one of the
[matchers](../reference/matchers.md), you can't describe it. You can
[supply your own tokens](lexer.md#using-your-own-lexer) instead.

**The source must outlive the tree.** Token text is borrowed from it.

**Rust 1.88 or newer.** Recursa uses the 2024 edition.

**The API still changes.** Recursa is in active development, and minor versions have removed
features. The [changelog](../changelog.md) lists what changed.
