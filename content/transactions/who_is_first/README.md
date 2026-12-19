The steps of two transactions are mixed. For each conflict, one of them was first:

```text
1 reads  x
2 writes x       conflict with the line before:  1 before 2
2 reads  y
1 writes y       conflict with the line before:  2 before 1
```

Draw an arrow for each of them. This picture is called the **precedence graph**. In the next section, it shows at a glance whether the mixture was harmless.

### Your task

Write `who_is_first`. It returns all pairs `(a, b)` for which a step of `a` comes before a conflicting step of `b`. Each pair is there once, and they are sorted.
