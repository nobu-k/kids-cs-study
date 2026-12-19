The tree contains the codes, but to encode a text you need them in a dictionary. So visit all leaves
and write down the way to each of them.

```text
             *
          0 / \ 1
           a   *             a   0
            0 / \ 1          c   100
             *   *           d   101
           0/ \1 0/ \1       b   110
           c  d  b  r        r   111
```

### Your task

Write `letter_codes`. It returns a dictionary with the code of each letter, as a text of the
characters `0` and `1`.

`add_codes` does the work with recursion. It gets a part of the tree and the way that leads there,
and adds the codes of all letters in this part to `codes`. `letter_codes` is provided and calls it
for the root, with an empty way.
