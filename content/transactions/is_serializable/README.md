A mixture is fine if the result is the same as if the transactions had run **one after the other**, in any order. Such a mixture is called *serializable*.

The arrows tell you. 1 before 2 and 2 before 3 is fine: 1, 2, 3. But 1 before 2 **and** 2 before 1 is impossible:

```text
1 --> 2 --> 3        fine: run them as 1, 2, 3

1 --> 2              a circle: there is no such order
^-----+
```

### Your task

Write the loop of `is_serializable`. As long as there is one, it removes the arrows that start at a transaction to which no arrow leads. If all arrows
disappear, there is no circle.

### You know this

It is the test for a circle from the topic Graph search, and the same as the order in which you can take courses.
