# The lexer

At each position in the source, the lexer compares all fixed tokens, patterns and matchers, and
the longest match wins. If there is a tie, a fixed token wins over a pattern, and then the
higher `priority` wins. A tie that these rules can't settle is a build error.

You can put the declarations in any order without changing what the grammar accepts.

## Why there are no custom lexer functions

Tokens are fixed text, regular expressions or one of the built-in
[matchers](../reference/matchers.md). You can't write your own lexer function in Rust, because
Recursa compares all the tokens with each other during the build to find the ones that overlap,
and it can't look inside a function. If none of these forms describes your token, use your own
lexer.

## Using your own lexer

`LexBuilder`, which is generated in your grammar module, passes tokens from another lexer to the
generated parser. Each token needs a kind from your grammar and a position in the source. The
tokens must be in order and must not overlap. If you want to keep comments, add them in the
same order with `append_trivia`.
