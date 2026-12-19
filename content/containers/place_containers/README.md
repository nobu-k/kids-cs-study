A large website has hundreds of containers on dozens of computers. Nobody wants to place them by hand. A program does it: for each container, it takes the **first computer** that still has enough
memory.

```text
computers   A: 8 GB     B: 8 GB

3 GB        A, 5 left
4 GB        A, 1 left
5 GB        B, 3 left
4 GB        no room: it has to wait
```

### Your task

Write `place_containers`. Return for each container the index of its computer, or `None`.

### Is this the best way?

No. To find the best one is a famous hard problem, *bin packing*, and no fast algorithm is known. But there is a simple improvement: place the largest ones first. Then all four containers of the example find room.
