Which tree is the best? The two rarest letters should have the longest codes, so they go to the bottom: unite
them first. Then go on in the same way.

```text
a: 5   b: 2   c: 1   d: 1   r: 2          c and d are the rarest ones

a: 5   b: 2   r: 2    2                   now b and r
                     / \
                    c   d

a: 5     2          4                     and so on, until a single tree is left
        / \        / \
       c   d      b   r
```

### Algorithm

1. Take the two trees with the **smallest numbers**, and unite them to one tree with a new root. Its
   number is the sum of the two numbers.
2. Repeat this until there is only one tree left.

### Your task

Write `build_tree`. The heap with the leaves from the last section is provided. Put each new tree into it, as an
item `(count, number, tree)`. The numbers continue where the leaves have ended: if two counts are equal, the
older tree is taken first.

The first tree that you take becomes the left side, the second one the right side. The text has at least two
different letters.
