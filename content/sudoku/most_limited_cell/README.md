Some puzzles are hard for the search, although it is correct. It begins with the first empty cell,
where perhaps six digits are possible. Five of them are wrong, and for each of them, it has to go
through thousands of possibilities before it notices.

### Algorithm

What would you do with a pencil? You would look for a cell in which only **one** digit is possible.
There you cannot be wrong. If there is no such cell, take one with two candidates: then you are
right half of the time.

So the better rule is: take the empty cell with the **fewest candidates**. It has another advantage.
If some cell has no candidates at all, this rule finds it immediately, and the search turns around
at once.

```text
empty cell       candidates
(0, 2)           1, 2, 4
(0, 3)           2, 6
...
(4, 4)           5                <---  take this one
```

### Your task

Write `most_limited_cell`. It returns the position (row, column) of the empty cell with the fewest
candidates. If there are several of them, any one is right. If there is no empty cell, return
`None`.

### Cost

This function does much more work than `first_empty`: it calculates the candidates of all empty
cells. But it makes the search so much shorter that it is worth it. For the hard puzzle in the next
section, `solve` is called 482 times with this rule. With `first_empty`, it is called 9,727,397
times.

Press **Measure** to see where the better rule begins to pay off.
