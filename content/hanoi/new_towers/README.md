There are three pegs. On the first one is a tower of disks, the largest at the bottom. Move the
whole tower to the last peg, with these rules:

- Move one disk at a time, and only the one at the top of a tower.
- Never put a disk on a smaller one.

```text
    =|=        |         |                  |         |        =|=
   ==|==       |         |       --->       |         |       ==|==
  ===|===      |         |                  |         |      ===|===
------------------------------        ------------------------------
   peg 0     peg 1     peg 2             peg 0     peg 1     peg 2
```

### The plan

Three questions come before the code:

1. **Model:** What matters is only which disks are on which peg. A number is enough for a disk: 1 is
   the smallest.
2. **Data structure:** You can reach only the top of each tower. You know a data structure like
   that: the **stack**. So the puzzle consists of three stacks.
3. **Algorithm:** **Recursion** does nearly all the work: to move a large tower, you first have to
   move a smaller one.

### Your task

Write `new_towers`. It returns a list of three stacks: one with all disks, and two empty ones. A
stack is a list, and its top is at the **end**, as in the topic about stacks.

```text
new_towers(3)   --->   [[3, 2, 1], [], []]
```
