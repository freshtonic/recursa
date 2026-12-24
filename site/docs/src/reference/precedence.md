# Precedence

Precedence decides how operators group. Recursa uses the same rules as bison.

## Declare levels

```rust,ignore
recursa::tokens! {
    // …
    precedence {
        left(bp = 10) { PLUS },
        left(bp = 20) { STAR },
        right(bp = 30) { CARET },
        right(bp = 35) { UMINUS },
        left(bp = 40) { BANG },
    }
}
```

- Levels go from the loosest to the tightest, with increasing `bp` values. The values only set
  the order.
- Each level is `left`, `right` or `nonassoc`.
- A name can be in one level only.
- A name that isn't a token, such as `UMINUS`, is a name for the level itself. At least one
  rule must use it with `#[parse(prec = …)]`.

## How a conflict is decided

The parser has a finished expression on its left and an operator token coming next. It must
either finish the current rule or continue with the new operator.

1. The level of the rule is the level of the last token in it that has one.
   `#[parse(prec = NAME)]` replaces that level. On a variant, it takes priority over the same
   attribute on the enum.
2. The level of the next token comes from the table.
3. The higher level wins. If the rule wins, the current expression is finished first.
4. If the levels are equal, `left` finishes the current rule, `right` continues with the new
   operator, and `nonassoc` is a syntax error.

If either side has no level, the conflict isn't decided and the build fails with `RCA0400`.

Precedence never decides between two rules that both want to finish at the same point. See
[Conflicts and lookahead](conflicts.md) for those.

## Restricted expressions

Sometimes a token has two uses, and precedence can't tell them apart. In SQL, `AND` is an
operator, but it is also part of `x BETWEEN a AND b`. The expression after `BETWEEN` must
stop at `AND`.

For this, declare a second enum that lists the variants you want to allow:

```rust,ignore
recursa::ast_node! {
    #[restricts(Expr)]
    pub enum SimpleExpr {
        Integer, Name, Parenthesized, Negate, Multiply, Add,
    }
}
```

Use `SimpleExpr` as a field type where only these variants are allowed. It isn't a new type
in the tree: the field still holds an `Expr`. The restriction also applies to operands at the
start and end of each variant, but not to operands inside brackets.

`#[restricts(Expr, leading)]` restricts only the operand at the start.

## Parentheses in printed output

If you build a tree in code, printing it may need parentheses that weren't in any source.
The pretty-printer adds them where the precedence levels require it. For this, an enum with
operators needs a variant that puts the expression between fixed tokens, such as
`Parenthesized(#[tok(LPAREN, this, RPAREN)] boxed!(Self))`. Without one, a grammar that
generates `Pretty` fails to build.
