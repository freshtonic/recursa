# Conflicts and lookahead

Recursa's parser decides what to do by looking at one token ahead. A conflict is a point
where one token isn't enough to decide. Every conflict is a build error, except for
[one at the end of the input](#the-one-case-that-is-settled-for-you).

| Code | Kind | What it means |
|---|---|---|
| `RCA0400` | Shift/reduce | The parser could finish a rule or continue with the next token |
| `RCA0401` | Reduce/reduce | The parser could finish two different rules |

If the conflict is about an operator, use [precedence](precedence.md). Otherwise, try to
restructure the rules first. The two features on this page are for the cases that remain.

## Choose the winner

`lr_conflict` settles one conflict. Put it on the rule that is involved:

```rust,ignore
#[parse(lr_conflict(
    action = reduce,
    against = SelectClause::Json,
    lookahead = { RPAREN },
    expect = 1,
))]
```

| Argument | Meaning |
|---|---|
| `action` | `shift` to continue, `reduce` to finish this rule, or `error` to refuse the input |
| `against` | The node or variant on the other side of the conflict |
| `lookahead` | The next tokens that the conflict is about |
| `expect` | How many table entries this should settle |

The declaration must match the conflict exactly. If you change the grammar later and the
conflict goes away, the declaration becomes an error.

## Lookahead filters

In SQL, `FORMAT` starts a clause when the next word is `JSON`, and can be a name everywhere else.
One token of lookahead can't tell these apart.

A lookahead filter gives the keyword a second name when certain tokens follow it:

```rust,ignore
recursa::tokens! {
    keywords {
        FORMAT => "FORMAT",
        JSON => "JSON",
    }
    lookahead {
        FORMAT_LA = FORMAT before { JSON },
    }
}
```

When `JSON` follows `FORMAT`, the parser sees `FORMAT_LA` instead of `FORMAT`. Everything else
about the token stays the same, including its text and position.

- The replacement always happens. If `JSON` follows, plain `FORMAT` is never tried.
- Where a rule names `FORMAT` and then something that can start with `JSON`, Recursa uses
  `FORMAT_LA` automatically.
- If `FORMAT` is the last token of a rule and `JSON` can follow the rule, accept both forms:
  write one variant with `#[token(FORMAT)]` and one with `#[token(FORMAT_LA)]`.
- A `precedence` level can use the new name.
- `#[sep(…)]` can't.

## The one case that is settled for you

Some conflicts can occur only at the end of the input. If two rules each wrap a single value
and compete only there, the one that is declared first wins. Both rules accept the same text, so the choice affects only which
type you get, and only if you parse a type that isn't the top of your grammar.
