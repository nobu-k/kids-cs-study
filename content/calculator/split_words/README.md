In this project you write a calculator that understands input like `2 * (3 + 4)`. At the end, it
even knows variables, so it is a tiny programming language. The programs that run Python or
translate Rust work in the same three steps:

```text
"2 * (3 + 4)"                          a text
      |      split_words
[2, *, (, 3, +, 4, )]                  a list of words
      |      parse_sum, parse_product, parse_factor
      *
     / \
    2   +                              a tree
       / \
      3   4
      |      evaluate
      14                               the result
```

### Your task

Write `split_words`. The words are called *tokens* in books about compilers. There are three kinds:

- Numbers like `12` and `3.5`: digits and points that follow each other.
- Names like `x` and `price`: letters that follow each other.
- Everything else is a word of its own, like `+` and `(`.

Spaces separate words, but they are not words themselves. The result is a list of texts.
