Imagine that water flows into the maze at `S`. After one second, it has reached all cells that are
one step away, after two seconds those that are two steps away, and so on:

```text
#######
#S12#8#
#1#3#7#
#2#456#
#3###7#
#######
```

### Algorithm

That is **breadth-first search**. It takes a cell from the front of the queue and puts its new
neighbors at the end. So the cells are visited in the order of their distance, and each of them is
found on a shortest way.

### Data structure

In the topic about graph search, the nodes were numbers, and lists could be used to store something
for each node. Here, the nodes are pairs. A **hash map** can have pairs as keys. It stores two
things at once:

- A cell that is a key *has been found*, so it must not be put into the queue again.
- The value is the cell *from which* it was found. The next section needs it for the way back.

### Your task

Write `explore`. It visits all cells that can be reached from the start, and returns the hash map (a
`dict` in Python). The start was not found from another cell, so its value is `None`.

`open_neighbors` from the last section is provided.

### Cost

O(n) for n cells: each cell gets into the queue once, and has four neighbors at most.
