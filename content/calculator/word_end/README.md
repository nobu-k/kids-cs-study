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

The words are called *tokens* in books about compilers. There are three kinds:

- Numbers like `12` and `3.5`: digits and points that follow each other.
- Names like `x` and `price`: letters that follow each other.
- Everything else is a word of its own, like `+` and `(`.

### Your task

Write `word_end`. A word begins at the position `start`. The function returns the position **behind** its last
character:

```text
 p  r  i  c  e  *  1  2
 0  1  2  3  4  5  6  7       word_end(0) is 5,  word_end(5) is 6,  word_end(6) is 8
```

In Rust, the text is a list of characters.
