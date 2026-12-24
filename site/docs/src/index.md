# Welcome aboard

Recursa is a parser generator for Rust. You describe the tree you want, note where
the punctuation goes, and it builds the lexer and the parser.

- **New here?** [Getting started](getting-started.md) builds a working parser for
  train timetables. It has four files and no prior knowledge of LR tables.
- **Ready for more?** The [guide](guide-words.md) covers words, shapes, operators and what
  to do with a tree, one short chapter each.
- **Stuck on something?** [How do I…?](how-do-i.md) has short answers to particular
  questions.
- **Wondering what's under the floor?** [How it works](how-it-works.md) covers the
  choices behind the lexer and parser, and what they cost you.
- **Know what you're looking for?** The [reference](reference.md) lists every
  setting and attribute.

The [front page](https://freshtonic.github.io/recursa/) has the train.

Most of the Rust samples come from two crates that CI compiles and tests:
[timetable](https://github.com/freshtonic/recursa/tree/main/examples/timetable) and
[signalbox](https://github.com/freshtonic/recursa/tree/main/examples/signalbox). If one of
those is wrong, the build falls over before you do. The rest are short excerpts.
