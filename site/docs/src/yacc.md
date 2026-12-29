# Coming from yacc or bison

Recursa generates the same type of parser as yacc and bison, and its precedence levels work in the
same way. What changes is that the types of the tree replace the rules and their actions.

## The same grammar in both

This is a bison grammar for arithmetic. The lexer is in another file, and so are the types and the
functions that the actions call:

```text
{{#include ../expressions.y}}
```

In Recursa, this is the whole grammar, with its lexer and types:

```rust,ignore
{{#include ../../../examples/expressions/src/grammar.rs:tokens}}

{{#include ../../../examples/expressions/src/grammar.rs:nodes}}
```

Each alternative becomes a variant. `Add` holds the two operands, and the `+` is an attribute because
the tree doesn't need it.

## Where things went

| yacc, bison or lex | Recursa |
|---|---|
| `%token` and a lex rule for fixed text | An entry in [`keywords` or `punctuation`](reference/tokens.md#fixed-tokens) |
| A lex rule for a name or a number | [`#[lex(pattern = "…")]`](guide/content-tokens.md) on a field |
| A lex rule with no action, to skip spaces | [`ignore` or `trivia`](guide/whitespace.md) |
| A rule with alternatives | An enum |
| A rule with one sequence | A struct |
| `$$ = …` and `$1` | The parser fills in the fields |
| `%union` and `%type` | The types of the fields |
| An empty alternative | [`Option<T>`](guide/lists.md) |
| A rule that repeats itself to make a list | `zero_or_many!(T)` or `one_or_many!(T)`, with `#[sep(COMMA)]` for commas |
| `'(' e ')' { $$ = $2; }` | [`#[group(prefix(LPAREN), suffix(RPAREN))]`](reference/precedence.md#parentheses) on the enum |
| `%left`, `%right`, `%nonassoc` | `left`, `right` and `nonassoc` in [`precedence`](reference/precedence.md), also from loosest to tightest |
| `%prec UMINUS` | `#[parse(prec = UMINUS)]` |
| `%start` | Every node can be parsed by itself. [`entry_points`](reference/grammar-settings.md#entry_points) limits that |
| `@$` and `@1` | [`span()`](guide/parsed-values.md#find-where-a-node-came-from) on a view of the node |
| An action that refuses the input with `YYERROR` | A [rejection rule](reference/rejections.md) or a [validation function](reference/validation.md) |

## What works differently

bison reports a conflict as a warning and picks a winner: it shifts, or uses the earlier rule. In
Recursa a [conflict](reference/conflicts.md) stops the build, with one exception at the end of the
input. `%expect 3` accepts any three shift/reduce conflicts, but in Recursa you name each one and say which rule
wins.

lex settles a tie between two patterns by their order in the file. Recursa takes a keyword or symbol
before a pattern, and settles a tie between two patterns by their `priority`.

## What has no equivalent

There is no `error` token, because Recursa stops at the first error. There are no actions in the
middle of a rule, so the parser can't change the lexer while it runs. If your lexer depends on start
conditions, look at the built-in [matchers](reference/matchers.md) first. They cover nested comments
and several kinds of quoted text. For anything else, you can
[use your own lexer](how-it-works/lexer.md#using-your-own-lexer).
