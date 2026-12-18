Before you look for the moves, find out how many there are. This is much easier, and it already
contains the main idea.

### Algorithm

Think about the **largest** disk. It has to get from peg 0 to peg 2. At this moment, all other disks
must be out of the way: not on peg 0, because they would be on top of it, and not on peg 2, because
they would be below it. So they are all on peg 1.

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

Parts 1 and 3 are the **same puzzle** with one disk less. The largest disk does not disturb them,
because every other disk may be put on it. And the smallest puzzle of all, with 0 disks, is solved
already.

### Your task

Write `count_moves`. It returns the number of moves for a tower with the given number of disks. Use
recursion: how do you get the number for n disks from the number for n - 1 disks?

Calculate the number for n - 1 disks only **once**, although you need it twice. Otherwise, the
number of calls doubles with each disk, and the test with 64 disks never ends.

### How long does it take?

According to a legend, monks are moving a tower of 64 disks, and the world ends when they have
finished. The last test tells you how many moves that are. With one move per second, they need more
than 500 billion years.
