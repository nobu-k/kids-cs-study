Your language works, so write a program in it. The greatest number that divides both `a` and `b` can be found with an
algorithm that is more than 2000 years old. Euclid wrote it down:

```text
a = 48   b = 18       48 % 18 = 12
a = 18   b = 12       18 % 12 = 6
a = 12   b = 6        12 % 6  = 0
a = 6    b = 0        the result is 6
```

In each round, `a` becomes `b`, and `b` becomes the remainder of the old `a` and the old `b`. When `b` is 0, `a` is the
result.

### Your task

Return a text: a program in **your own language** that prints the result. The tests put the lines `a = ...` and `b = ...`
in front of it.
