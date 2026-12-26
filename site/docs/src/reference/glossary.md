# Glossary

**Admission**: a named set of keywords that a token can also match. See
[Keywords as names](keyword-sets.md).

**Arena**: a block of memory that holds many values and is freed all at once. See
[`arena_ast`](grammar-settings.md#arena_ast).

**AST**: abstract syntax tree. The tree of values that a parse returns, without the
punctuation.

**Category**: a group of keywords. A keyword is in one category at most. See
[Keywords as names](keyword-sets.md).

**Conflict**: a point in a grammar where the parser can't decide what to do from the next
token. See [Conflicts and lookahead](conflicts.md).

**Content token**: a token whose text you keep, such as a name or a number. See
[Tokens with text](../guide/content-tokens.md).

**Entry point**: a node that you can parse directly. See
[`entry_points`](grammar-settings.md#entry_points).

**Fixed token**: a token that always has the same text, such as a keyword or a comma. See
[Fixed tokens](../guide/tokens.md).

**Flag**: an extra mark on a keyword, used to build sets. A keyword can have several flags. See
[Keywords as names](keyword-sets.md).

**Island**: a part of a document that your grammar describes, with other text around it. See
[Document framing](framing.md).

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

**Precedence level**: a row in the `precedence` table. It says how tightly its operators bind. See
[Precedence](precedence.md).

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
