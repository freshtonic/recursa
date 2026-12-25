# The local Explorer

The `recursa-explorer` crate shows your grammar in a web page on your own computer. See
[Explore a grammar in the browser](../how-to/explorer.md) for how to start it.

## The page

The page has three columns.

**Source** is an editor. It colours the tokens and underlines errors. If the source is
invalid, you see the errors and no tree.

**AST** shows the tree. Open a node to see its fields, tokens and positions. Point at some
source to select the innermost node there, or point at a node to highlight its source. You
can also use the arrow keys, Home, End, Enter and Space.

**Grammar** lists the nodes, variants and tokens. If the grammar supports them, there are two
more tools:

- **Pretty** prints the tree. You can use the result to replace the source.
- **Sample** creates a random tree from a number that you enter. The same number always
  gives the same tree.

## Security and limits

- The server accepts connections from your own computer only (`127.0.0.1`), on a free port
  that the operating system chooses.
- It works without a network connection.
- It isn't meant to run as a public service, and it has no option to do so.
- The protocol between the page and the server is private and can change in any release.
