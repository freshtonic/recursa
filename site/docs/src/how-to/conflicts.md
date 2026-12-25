# Fix a grammar conflict

A conflict means that the parser can reach a point where two rules both apply and it
can't tell which to use. Recursa reports it as a build error. For example, this is what
you get if `+` has no precedence:

```text
error[RCA0400] analysis at src/grammar.rs: shift/reduce conflict in state 7 on
lookahead `PLUS`; declare a precedence level for the lookahead token, or add
`#[parse(prec = NAME)]` to the rule that reduces
```

After `1 + 2`, if the next token is another `+`, the parser could finish the first addition
or start a new one. The `evidence` lines below the message show both choices.

Try these fixes in order:

1. **The conflict is about an operator.** [Declare its precedence](precedence.md).
2. **Two rules begin or end with the same tokens.** Restructure them so that the next token
   decides. It often helps to move the shared part into one struct.
3. **A keyword has a different meaning because of the word after it.** Use a
   [lookahead filter](../reference/conflicts.md#lookahead-filters).
4. **You know which rule should win.**
   [Name the conflict and the winner](../reference/conflicts.md#choose-the-winner) in the
   grammar.
