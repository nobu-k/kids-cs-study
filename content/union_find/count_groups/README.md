A typical question is: are all computers connected? This is the case if there is only one group
left. So let us count the groups.

A slow way would be to call `find` for every element and to count the different results. There is a
simpler one. Look at the list once more and think about what every group has exactly once:

```text
element   0   1   2   3   4   5   6
parent    1   1   1   2   5   5   6        three groups
```

### Your task

Write `count_groups`. It returns the number of groups. The solution is very short if you have the
right idea.

### Keeping count

Many programs do not count at all. They start with the number of elements, because each element is a
group at first, and subtract 1 whenever `union` returns true.
