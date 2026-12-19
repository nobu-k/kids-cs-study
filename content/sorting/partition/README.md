Merge sort needs a second list to merge into. **Quicksort** works in the list itself. Its main step
chooses a number, the **pivot**, and arranges the others around it: the smaller ones to its left,
the larger ones to its right.

In the topic Vector, there is a version with two groups. This one has three, because numbers equal
to the pivot are in the right place between the others. That helps a lot if a list has many equal
numbers.

```text
[ 5 | 2 | 9 | 5 | 1 | 7 | 5 ]        the pivot is 5

[ 2 | 1 | 5 | 5 | 5 | 7 | 9 ]
  smaller   equal     larger
```

### Algorithm

While you go through the list, it has four parts:

```text
[ smaller | equal | not looked at yet | larger ]
          ^start  ^i                  ^end
```

Look at the number at `i`, the first one that you have not looked at yet:

- It is **smaller** than the pivot: swap it with the one at `start`. Both `start` and `i` move on.
- It is **larger**: move `end` one to the left, and swap the number with the one that is there now.
  Do not move `i`, because you have not looked at the number that came from there.
- It is **equal**: just move `i` on.

### Your task

Write `partition` for the positions from `low` up to, but not including, `high`. The pivot is chosen
already, and the three positions have their first values: nothing has been looked at yet, and the three groups
are empty. Return two positions: where the group of equal numbers begins, and where it ends (the
position after its last number).
