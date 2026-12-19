The last rule: a sum consists of one or more products, with `+` or `-` between them.

This is nearly the same function as the one before. And now something nice happens: everybody knows
that multiplication comes before addition, but you need not write any code for it. It follows from
the rules. When `parse_sum` reads `2 + 3 * 4`, it calls `parse_product` after the plus sign. That
function takes the whole `3 * 4`, so it is deeper in the tree:

```text
2 + 3 * 4                  2 * 3 + 4

    +                          +
   / \                        / \
  2   *                      *   4
     / \                    / \
    3   4                  2   3
```

### Your task

Write `parse_sum`.

### In real programming languages

Python has a rule like this for each level: for `or`, for `and`, for `not`, for comparisons, for
sums, for products, and so on. A parser that has one function for each rule is called a *recursive
descent parser*. Many compilers are written in this way, also the one for Rust.
