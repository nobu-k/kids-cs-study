You have just seen how annoying the positions are: if you insert a line, all jumps behind it are wrong. So programmers
soon invented **labels**, names for positions:

```text
again:                     again = 0
    load 0         0
    jump_if_zero end   1
    subtract 3     2
    store 0        3
    jump again     4
end:                       end = 5
    stop           5
```

A label has a line of its own that ends with a colon. It is **not** an instruction, so it has no position. It means the
position of the instruction after it.

### Your task

Write `find_labels`. It returns the position of each label. The lines have no spaces at their ends.
