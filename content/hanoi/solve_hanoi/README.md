You have the towers, the rules, and the list of the moves. Put them together and watch how the tower
gets to the other side:

```text
[2, 1]  []   []
[2]     [1]  []
[]      [1]  [2]
[]      []   [2, 1]
```

### Your task

Write `solve_hanoi`. It returns all situations from the first to the last one: the towers at the
start, after the first move, after the second move, and so on. For n moves, that are n + 1
situations.

Use `new_towers`, `find_moves` and `move_disk` from the earlier sections.

Put a **copy** of the towers into the result each time. Otherwise, the result contains the same
towers again and again, and all of them show the end. In Python, remember that `list(towers)` copies
only the outer list. In Rust, `clone` copies everything.

### Looking back

It is worth noticing what the program does *not* do: it does not try anything out. In the other
puzzles, a search goes through many possibilities. Here, thinking about the largest disk has shown
the way directly. If you find such an idea, you do not need a search.
