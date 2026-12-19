A printer can be used by one program only, and so can a file. Suppose program 0 has the printer and waits for the file, and
program 1 has the file and waits for the printer. Both wait forever. This is a **deadlock**.

```text
0 -> 1 -> 2 -> 0        a circle: everybody waits, and nobody will ever go on

3 -> 4                  4 does not wait, so it will finish, and then 3 can go on
```

Who waits for whom is a graph. Each program waits for at most one other.

### Your task

Write `is_stuck`. `waits_for` has the program that each waiting program waits for. Programs that can work are not in it.
Return whether `program` has to wait forever. This is also the case if it only waits for somebody in a circle.
