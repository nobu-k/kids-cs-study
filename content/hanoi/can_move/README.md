A program that solves a puzzle should know its rules. Then it can notice when something goes wrong,
instead of showing a wrong solution.

### Model

A **move** takes the top disk of one peg (the source) to another peg (the target). So a move is
described by two numbers. There is no need to say which disk is moved, because there is only one
possibility.

```text
   |         |         |
 ==|==       |         |          from 0 to 1?   no, 2 is larger than 1
===|===     =|=        |          from 1 to 0?   yes
------------------------------    from 2 to 0?   no, there is no disk
 peg 0     peg 1     peg 2        from 0 to 2?   yes
```

### Your task

Write `can_move`. It returns whether the top disk of `source` may be put on `target`. There are
three cases:

1. The source has no disks.
2. The target has no disks.
3. Both have disks. Compare the ones at the top.
