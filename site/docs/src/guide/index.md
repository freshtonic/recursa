# Guide overview

The guide explains each part of a grammar, one topic on each page. It uses one example
throughout: a small language that controls lights and makes announcements.

```text
{{#include ../../../../examples/lighting/evening.lights}}
```

The complete grammar is in the
[lighting example](https://github.com/freshtonic/recursa/tree/main/examples/lighting).

## What is on each page

**Tokens**

- [Fixed tokens](tokens.md): keywords and punctuation
- [Tokens with text](content-tokens.md): names, numbers and strings
- [Whitespace and comments](whitespace.md)

**The tree**

- [Nodes](nodes.md): the structs and enums of your tree
- [Lists, options and boxes](lists.md)
- [Operators](operators.md)
- [Design a precise AST](precise-asts.md)

**Using the result**

- [Parsed values](parsed-values.md)
- [Generated traits](traits.md)
- [Visitors](visitors.md)
- [Pretty-printing](printing.md)

Next: [Fixed tokens](tokens.md)
