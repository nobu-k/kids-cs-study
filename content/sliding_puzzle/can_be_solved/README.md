If you take the 7 and the 8 out of the frame and swap them, the puzzle has **no solution**. A search
would go through all 181,440 boards before it notices.

### Model

Read the tiles row by row, without the gap. An **inversion** is a pair of tiles in which the larger
one comes first:

```text
1 2 3
4 5 6   --->   1 2 3 4 5 6 8 7     one inversion: 8 before 7
8 7
```

What does a move change?

- A move to the **left or right** does not change the order.
- A move **up or down** jumps over two other tiles. Each of these pairs becomes an inversion or
  stops being one, so the number changes by 2 or stays the same.

In both cases, an even number stays even, and an odd number stays odd. The solved board has 0
inversions. So from a board with an *odd* number, you will never get there.

All boards with an even number can be solved, but that is harder to prove.

### Your task

Write `can_be_solved`. It counts the inversions and returns whether their number is even. Do not
count the gap.

### Cost

36 pairs. Compare that with 181,440 boards! Something like the number of inversions modulo 2, which
stays the same with every move, is called an **invariant**. It is worth looking for one in every
puzzle.
