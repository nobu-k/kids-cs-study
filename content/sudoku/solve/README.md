### Algorithm

How do you solve a puzzle with 51 empty cells? Fill *one* cell, and then solve a puzzle with 50
empty cells. That is recursion again:

1. Choose an empty cell. If there is none, the puzzle is solved.
2. Write the first candidate into the cell, and try to solve the rest.
3. If that did not work, try the next candidate.
4. If no candidate has worked, **make the cell empty again** and report that there is no solution
   this way. Then the call before this one tries its next candidate.

```text
                  5 3 . . 7 ...
               1 /      | 2    \ 4
       5 3 1 . 7     5 3 2 . 7     5 3 4 . 7
        /    \         /   \          |
      ...    ...     ...   ...       ...
    dead ends       dead ends      solution
```

Step 4 gives the method its name, **backtracking**. If you forget it, wrong digits stay in the grid
and disturb the rest of the search.

### Your task

Write `solve`. It fills the grid and returns true. If there is no solution, it returns false, and
the grid must be the same as before.

`choose_cell` is a *function*. Call it as `choose_cell(grid)` to get the next empty cell, or `None`.
The tests use `first_empty` from the last section. So you can exchange the rule later without
changing `solve`.

### Cost

In the worst case, the number of possibilities grows exponentially with the number of empty cells.
For the sample, the function is called about 4,000 times, which takes no noticeable time. Other
puzzles need many millions of calls.
