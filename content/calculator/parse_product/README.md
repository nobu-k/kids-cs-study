The next rule: a product consists of one or more factors, with `*` or `/` between them.

### From left to right

What is `8 / 4 / 2`? It is 1, because we calculate from the left: first 8 / 4, then the result
divided by 2. If you did 4 / 2 first, the result would be 4. So the operation on the left has to be
deeper in the tree:

```text
        /
       / \
      /   2            8 / 4 / 2
     / \
    8   4
```

### Algorithm

Parse the first factor. As long as the next word is `*` or `/`, take it, and parse another factor.
The tree that you have so far becomes the **left side** of a new operation.

### Your task

Write `parse_product`. Do not take any other word from the list: if the next one is `+` or `)`, the
product is finished, and the word is for somebody else.
