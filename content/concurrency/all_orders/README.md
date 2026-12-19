To be sure that a program with threads is correct, it has to be right in **every** order. How many are there? With two steps
for each thread, there are six:

```text
0011   0101   0110   1001   1010   1100
```

### Your task

Write the recursive function `all_orders`. Thread 0 has `a` steps left, and thread 1 has `b`. Return a list of all orders,
in any order.
