Three friends take a photo and stand side by side. In which orders can they do that?

```text
first 1, then all orders of 2 and 3:     [1, 2, 3]  [1, 3, 2]
first 2, then all orders of 1 and 3:     [2, 1, 3]  [2, 3, 1]
first 3, then all orders of 1 and 2:     [3, 1, 2]  [3, 2, 1]
```

Each of them can be first. For each possibility, the others stand next to them in **all** their orders,
and that is the same problem with one person less. So there are as many recursive calls as elements: a
loop chooses the first one, and the recursion does the rest.

### Your task

Write `permutations`. It returns a list of all orders, each of them a list. It does not matter which
order comes first. All items are different.

### Cost

For n elements, there are n · (n - 1) · … · 2 · 1 orders. This is called **n factorial**, written n!, and
it grows even faster than 2ⁿ: for 10 elements, there are 3,628,800 orders, and for 20, a fast computer
would need many years.

### Try everything, but cleverly

With `subsets` and `permutations`, you can solve many puzzles by trying everything. Good programs do it
step by step and give up a beginning **as soon as** it is clear that it cannot work. This is called
*backtracking*, and it solves a Sudoku in the chapter of that name.
