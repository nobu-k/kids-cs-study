If you take the 7 and the 8 out of the frame and put them back the wrong way round, the puzzle has
**no solution**. A search would go through all 181,440 boards before it notices. There is a much
faster way to find out.

### Model

Read the tiles row by row, without the gap. An **inversion** is a pair of tiles in which the larger
one comes first:

```text
1 2 3
4 5 6   --->   1 2 3 4 5 6 8 7     one inversion: 8 before 7
8 7
```

What does a move do to the number of inversions?

- If a tile moves to the **left or right**, the order of the tiles does not change at all.
- If a tile moves **up or down**, it jumps over exactly two other tiles in this order. Each of these
  two pairs either becomes an inversion or stops being one. So the number changes by 2, or it stays
  the same.

In both cases, an even number stays even, and an odd number stays odd. The solved board has 0
inversions. So from a board with an *odd* number, you will never get there.

It is also true that all boards with an even number can be solved, but that is harder to prove.

### Your task

Write `can_be_solved`. It counts the inversions and returns whether their number is even. Do not
count the gap.

### Cost

36 pairs. Compare that with 181,440 boards! Something like the number of inversions modulo 2, which
stays the same with every move, is called an **invariant**. It is worth looking for one in every
puzzle.
