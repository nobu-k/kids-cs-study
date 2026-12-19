3⁵ means 3 · 3 · 3 · 3 · 3. The first idea: 3⁵ is 3⁴ · 3, so the smaller problem has an exponent that
is smaller by one. For an exponent of a million, that makes a million calls inside each other. That is
too many, and the program is stopped.

But a problem may also become smaller **much faster**:

```text
3¹⁰  =  3⁵ · 3⁵             the exponent is even
3⁵   =  3² · 3² · 3         the exponent is odd: one more factor
3²   =  3¹ · 3¹
3¹   =  3⁰ · 3⁰ · 3
3⁰   =  1
```

### Your task

Write `power`, so that each call halves the exponent. You do not need `**` or `pow` for it.

Both halves are the same number, so calculate it only **once**. If you call the function twice, there
are two calls, then four, then eight, and you have won nothing.

### Cost

Each call halves the exponent: **O(log n)**. For a million, 20 calls are enough. All good recursive
algorithms for large data work like this one: they halve the problem, and do not only take one element
away.

### In standard libraries

`pow` in Rust and `pow` in Python do the same with a loop. Many secure connections on
the web depend on it: they need powers whose exponents have hundreds of digits.
