# Error codes

Every error has a code that starts with `RCA`. The code stays the same even if the message changes,
so you can search for it.

## Build errors

A build error shows the code, the position in your grammar and usually how to fix it. These
are the ones you are most likely to see:

| Code | Meaning |
|---|---|
| `RCA0400` | [Shift/reduce conflict](conflicts.md): finish a rule or continue? |
| `RCA0401` | [Reduce/reduce conflict](conflicts.md): two rules finish at the same point |
| `RCA1017` | The Cargo features skip a [language version](configurations.md) |
| `RCA3106` | A token name isn't declared |
| `RCA3113` | `#[tok]` or another removed attribute is used. The message says what to write instead |
| `RCA3110` | Two `matchers`, `literals` or `lexer_tokens` entries have the same name |
| `RCA3123` | Two keywords have the same name |
| `RCA3132` | A lookahead entry uses a token that isn't in this build |
| `RCA3133` | A precedence level uses a token that isn't in this build |
| `RCA3144` | A `#[reject]` or `#[classify]` attribute is incomplete or invalid |
| `RCA3145` | A [rejection rule](rejections.md) is on something that can't have it |
| `RCA3146` | A rejection rule uses an unknown variant |
| `RCA3147` | A `pair` or `once` names the same variant twice |
| `RCA3148` | Two rejection rules have the same pair |
| `RCA3149` | A rejection rule uses a variant that isn't in this build |
| `RCA3152` | `#[prefix]` or `#[suffix]` is on an optional list, where it [could mean two things](../guide/lists.md#tokens-on-a-list-field), or `#[prefix_each]` or `#[suffix_each]` isn't on a list |
| `RCA3153` | `#[sep]` uses the name of a [lookahead filter](conflicts.md#lookahead-filters) |
| `RCA3154` | One variant or text is classified twice |
| `RCA3155` | A rule about text has no matching `#[classify]` |
| `RCA3211` | The pretty-printer may need to add a space or a line break where the grammar [doesn't skip them](../guide/printing.md#before-you-start) |
| `RCA9105` | If the message says that `Pretty` can't repair precedence, an enum with operators has no [parentheses](precedence.md#parentheses). Add `#[group(…)]` to it |

Apart from that case, codes from `RCA9000` up are errors in Recursa itself. Please
[report them](https://github.com/freshtonic/recursa/issues).

## Lexer errors

`diagnostic_code()` returns the code of a lexer error.

| Code | Meaning |
|---|---|
| `RCA4000` | This text isn't a token |
| `RCA4001` | A `same_delimiter` region has no end |
| `RCA4002` | A `nested` region has no end |
| `RCA4004` | An excluded character follows a `next_exclusion` match |

## Parser errors

`code()` returns the code of a `ParseError`, and `kind()` returns the matching
`ParseErrorKind`.

| Code | Kind | Meaning |
|---|---|---|
| `RCA4000` | `LexicalError` | The input contains a lexer error |
| `RCA4100` | `UnexpectedToken` | This token isn't allowed here |
| `RCA4101` | `UnexpectedEof` | The input ended too early |
| `RCA4103` | `InvalidTokenSpan` | A token's position is outside the source |
| `RCA4104` | `GrammarMismatch` | The tokens came from a different grammar |
| `RCA4105` | `DeclaredRejection` | A [rejection rule](rejections.md) or [validation function](validation.md) refused the input |

[Document framing](framing.md#errors) has its own codes, which start with `RCA5`.
