There is nothing to write in this section. All parts are finished, so put them together: take all
walls, shuffle them, open those that connect two groups, and draw the result.

Press **Run** several times. You get a different maze each time. Change `WIDTH` and `HEIGHT` to get
larger ones.

### Solve it with your own program

The program prints the maze as a function call. Copy the whole output, open the last section of the
chapter **Maze**, and paste it after your `solve_maze` function. When you press Run there, your
program solves a maze that your other program has built. (This works in Python. In Rust, only
functions can be at this place.)

### What union-find does here

With 20 x 10 cells, there are 370 walls, and for each of them the program asks: is there already a
way between these two cells? Searching for a way each time would work, too, but it would look at
most of the maze again and again. Union-find answers with a few steps.

Try 100 x 100 cells, but only if your screen is large enough.
