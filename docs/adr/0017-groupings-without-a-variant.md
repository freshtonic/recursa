# Accept grouping parentheses without a variant

Status: accepted

Design: [`docs/declared-precedence.md`](../declared-precedence.md), "Groupings".

An enum with operators used to need a variant for its parentheses, such as
`Parenthesized(#[tok(LPAREN, this, RPAREN)] boxed!(Self))`. The shape of a tree already says how its
operators group, so the variant adds nothing that the tree lacks, and every `match` must handle it.
It also breaks the round trip of a tree that is built in code: `Multiply(Add(a, b), c)` prints as
`(a + b) * c`, which parses to a tree with one more node.

An enum can now declare `#[group(LPAREN, this, RPAREN)]`. The parser accepts the parentheses and
returns the value between them, and `Pretty` writes the ones that precedence needs. The language and
the LR tables are those of a grammar with the variant.

Formatting therefore removes redundant parentheses, including ones that an author added for clarity.
That is the default, because it is the simplest rule. A grammar that must keep them says
`#[group(LPAREN, this, RPAREN, redundant = keep)]`. The parse records the tokens beside the span of
the value, so the option changes no tree. Several pairs around one value are still written as one.

The option belongs to the grouping, and not to `PrettyConfig` or the public API of `PrettyContext`,
because it has no meaning for a grammar without a grouping.

A variant remains the way to model parentheses that have a meaning of their own.

We rejected three other forms. A declaration in the `precedence` block would apply to every enum
with operators, and two such enums that contain each other, as SQL expressions and queries do, would
conflict. A variant marked as transparent would stand in the source and never exist in the type. A
variant that `==` ignores would still be in every `match`.

A restricted expression lists variants by name, and a grouping has none. It admits the grouping of
its base unless it says `ungrouped`, because `Pretty` can repair a value at a restricted site only
when the grouping is admitted there.
