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
- A name can be in one level only, even with
  [opposite conditions](tokens.md#entries-for-some-builds-only).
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

Precedence never decides between two rules that both want to finish at the same point. That is a
[reduce/reduce conflict](conflicts.md).

## Restricted expressions

In SQL, `AND` is an operator, but it's also part of `x BETWEEN a AND b`. The expression after
`BETWEEN` must stop at `AND`, and precedence can't express that. Declare a second enum that lists
the variants you want to allow there:

```rust,ignore
recursa::ast_node! {
    #[restricts(Expr)]
    pub enum SimpleExpr {
        Integer, Name, Negate, Multiply, Add,
    }
}
```

Use `SimpleExpr` as a field type where only these variants are allowed. The field in the tree
still holds an `Expr`. The restriction also applies to operands at the
start and end of each variant, but not to operands inside brackets.

`#[restricts(Expr, leading)]` restricts only the operand at the start.

`#[group(…)]` on the base also applies to the restricted expression. To refuse the parentheses
there, write `#[restricts(Expr, ungrouped)]`.

## Parentheses

`#[group(prefix(OPEN), suffix(CLOSE))]` on an enum lets a value stand between two tokens:

```rust,ignore
recursa::ast_node! {
    #[group(prefix(LPAREN), suffix(RPAREN))]
    pub enum Expr {
        Integer(Integer),
        Multiply(boxed!(Self), #[prefix(STAR)] boxed!(Self)),
        Add(boxed!(Self), #[prefix(PLUS)] boxed!(Self)),
    }
}
```

The parentheses aren't part of the tree. `(a + b) * c` is a `Multiply` that holds an `Add`, which
already says how the operators group.

The pretty-printer writes parentheses only where the precedence levels need them, also around a
tree that you build in code. By default, formatting removes the others:

| Source | Printed |
|---|---|
| `(a + b) * c` | `(a + b) * c` |
| `(a * b) + c` | `a * b + c` |
| `((a))` | `a` |

To keep the parentheses that an author added for clarity, add `redundant = keep`:

```rust,ignore
#[group(prefix(LPAREN), suffix(RPAREN), redundant = keep)]
```

`(a * b) + c` then prints unchanged, and `((a))` prints as `(a)`, because two pairs around the same
value become one. The tree is the same as without the option. A tree that you build in code has no
source, so it still gets only the parentheses that it needs. The default is `redundant = drop`.

The source position of a value doesn't include the parentheses around it, but the position of
the node that holds the value does.

### Parentheses with a meaning

In Lua, `(f())` keeps only the first result of the call, so the parentheses do more than group. To
see them in the tree, use a variant instead of `#[group(…)]`:

```rust,ignore
Parenthesized(#[prefix(LPAREN)] #[suffix(RPAREN)] boxed!(Self)),
```

The pretty-printer then keeps every pair that was in the source. If it must add a pair to a tree
that you built in code, the printed text parses to a tree with an extra `Parenthesized`.

An enum with operators needs one of the two. Without either, a grammar that generates `Pretty`
fails to build with [`RCA9105`](errors.md#build-errors). An enum with both has a [conflict](conflicts.md), and also fails to build.
