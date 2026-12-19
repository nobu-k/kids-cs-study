When a program ends, its place becomes a hole again. After a while, there are many small holes, and some of them are
direct neighbors:

```text
holes     (10, 5)  (15, 15)  (40, 10)  (50, 2)

10     15              30         40        50 52
|  5   |      15       |  in use  |   10    |2 |
```

A program of size 18 would not fit into any of them, although there is a free place with 20 addresses. So neighbors have
to be merged:

```text
holes     (10, 20)  (40, 12)
```

### Your task

Write `merge_holes`. It returns a new list, in which neighbors are merged. The holes are sorted by their addresses.
