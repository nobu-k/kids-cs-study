**Quicksort** sorts without a second list. Its main step chooses a number, the **pivot**, and puts
the smaller ones to its left and the larger ones to its right.

Numbers equal to the pivot form a third group between the others. That helps if many numbers are
equal.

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

Look at the number at `i`:

- It is **smaller** than the pivot: swap it with the one at `start`. Both `start` and `i` move on.
- It is **larger**: move `end` one to the left, and swap the number with the one there. Do not move
  `i`, because the number that came from there is new.
- It is **equal**: just move `i` on.

### Your task

Write `partition` for the positions from `low` up to, but not including, `high`. The pivot and the
first values of the three positions are given. Return where the group of equal numbers begins, and
where it ends (the position after its last number).
