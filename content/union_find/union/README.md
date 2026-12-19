At first, each element is a group of its own, and its own parent: `[0, 1, 2, 3]`. Then groups are
united, one pair after the other.

To unite two groups, let the root of one tree point to the root of the other one. Nothing else has
to change. All elements of the first tree now find the new root, because their way leads through the
old one.

```text
union of 3 and 4

      1         5                      1
     / \        |                    / | \
    0   2       4        --->       0  2  5
        |                              |  |
        3                              3  4
```

### Your task

Write `union`. It unites the groups of `a` and `b`, and returns whether they were different groups
before. If `a` and `b` are in the same group already, it changes nothing and returns false.

Why not just make `a` the parent of `b`? Because `b` already has a parent, which would be lost, and
with it a part of the group.
