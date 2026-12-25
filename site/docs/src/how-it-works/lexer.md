# The lexer

The lexer compares all fixed tokens, patterns and matchers at each position in the source. The
longest match wins. If there is a tie, a fixed token wins over a pattern, and then the higher
`priority` wins.

The order of declarations never matters. You can rearrange a grammar without changing what it
accepts. If a tie can't be settled, it is a build error.

## Why there are no custom lexer functions

You can't write your own lexer code in Rust. Tokens are fixed text, regular expressions or
one of the built-in [matchers](../reference/matchers.md).

The advantage is that Recursa can check every token when it builds your crate. It can find
patterns that overlap, for example. It couldn't do that if a token were defined by arbitrary
code.

The disadvantage is that a token that doesn't fit any of these forms can't be described.

## Using your own lexer

If you already have a lexer, you can pass its tokens to the generated parser through
`LexBuilder`, which is generated in your grammar module. Each token needs a kind from your
grammar and a position in the source. The tokens must be in order and must not overlap.
