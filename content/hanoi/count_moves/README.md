Before you look for the moves, find out how many there are. This contains the main idea already.

### Algorithm

Think about the **largest** disk. When it moves from peg 0 to peg 2, no other disk may be in the
way, neither above nor below it. So they are all on peg 1.

```text
    |         |         |                  |         |         |
    |        =|=        |                  |        =|=        |
 ===|===    ==|==       |       --->       |       ==|==    ===|===
------------------------------        ------------------------------
```

That means there are three parts:

1. Move the n - 1 smaller disks to peg 1.
2. Move the largest disk to peg 2.
3. Move the n - 1 smaller disks to peg 2.

Parts 1 and 3 are the **same puzzle** with one disk less. And with 0 disks, the puzzle is solved
already.

### Your task

Write `count_moves`. It returns the number of moves for a tower with the given number of disks. Use
recursion: how do you get the number for n disks from the number for n - 1 disks?

Call the function only **once** for n - 1 disks, although you need the number twice. Otherwise, the
test with 64 disks never ends.

### How long does it take?

According to a legend, monks are moving a tower of 64 disks, and the world ends when they have
finished. The last test tells you how many moves that are. With one move per second, they need more
than 500 billion years.
