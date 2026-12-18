All parts are ready:

```text
text  --parse_sudoku-->  grid  --solve-->  filled grid  -->  text
                                  |
                                  +-- most_limited_cell    where to go on
                                  +-- candidates           what to try
```

### Your task

Write `solve_sudoku`. It gets a puzzle as text and returns the solution as text: nine lines with
nine digits, and no line break after the last one. If there is no solution, it returns `None`.

Use `solve` together with `most_limited_cell`. With `first_empty`, the solution is the same, but the
hard puzzle takes 20,000 times as many calls. In Python, you will probably press Stop before it is
finished.

### Looking back

Two ideas have solved this puzzle. **Backtracking** goes through the possibilities without
forgetting one, and **deciding the easy things first** keeps their number small. The computer does
not know any of the tricks that people use for hard puzzles.

You can use the same method whenever many decisions have to fit together: placing eight queens on a
chessboard so that they do not attack each other, coloring a map, or making a timetable for a
school. Each time, you need a function for the next decision, and one for the possible choices.
