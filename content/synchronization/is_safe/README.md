Programs announce how much memory they will need at most. They get it bit by bit, and give everything back at the end. The operating system has 3 units left. Is that enough?

```text
           holds    still needs
program A    5         4
program B    2         2          3 are free: B can finish, then there are 5
program C    2         6

5 free: A can finish, then there are 10. Then C. The state is safe.
```

In a **safe** state, there is an order in which all of them can finish. So before each wish, the system asks: would the state still be safe afterwards? If not, the program has to wait. A careful banker lends
money in the same way.

### Your task

Write `is_safe`. Each program is a pair: what it holds, and what it still needs at most.
