# Glossary

**Arena**: a block of memory that holds many values and is freed all at once. See
[`arena_ast`](grammar-settings.md#arena_ast).

**AST**: abstract syntax tree. The tree of values that a parse returns, without the
punctuation.

**Conflict**: a point in a grammar where the parser can't decide what to do from the next
token. See [Conflicts and lookahead](conflicts.md).

**Content token**: a token whose text you keep, such as a name or a number. See
[Tokens with text](../guide/content-tokens.md).

**Fixed token**: a token that always has the same text, such as a keyword or a comma. See
[Fixed tokens](../guide/tokens.md).

**LALR(1)**: the kind of parser that Recursa generates. It reads the input from left to right
and looks at one token ahead. See [The parser](../how-it-works/parser.md).

**Left recursion**: a rule that starts with itself, such as an addition whose left side is
another expression.

**Lexer**: the part that splits source text into tokens.

**Lookahead**: the tokens after the current position that the parser may look at before it
decides.

**Matcher**: a built-in way to find a token that a regular expression can't describe. See
[Matchers](matchers.md).

**Node**: a type in the AST, declared with `ast_node!`. It is also a rule of the grammar.

**Railroad diagram**: a drawing of a grammar rule. Follow the line from left to right to see
what the rule accepts.

**Reduce**: to finish a rule and build its node.

**Shift**: to accept the next token and move on.

**Span**: a range of positions in the source.

**Synthetic value**: a tree that was built in code instead of parsed. It has no spans.

**Trivia**: whitespace and comments that are kept beside the tree. See
[Whitespace and comments](../guide/whitespace.md).

**View**: a node together with its position in the source. See
[Parsed values](../guide/parsed-values.md#find-where-a-node-came-from).
