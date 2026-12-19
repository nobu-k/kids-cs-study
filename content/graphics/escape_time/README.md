At last, a picture that nobody has drawn. For each point `(x, y)`, repeat this calculation, beginning with `a = 0` and `b = 0`:

```text
new a = a·a - b·b + x
new b = 2·a·b + y
```

For some points, the numbers become larger and larger: they **escape**. Others stay small forever. Color each point according to the number of rounds
until it escapes. The result is the *Mandelbrot set*. However much you enlarge it, there are always new shapes.

### Your task

Write `escape_time`. It returns the number of the first round, beginning with 1, after which `a·a + b·b` is greater than 4. If this does not happen within
`limit` rounds, return `limit`.
