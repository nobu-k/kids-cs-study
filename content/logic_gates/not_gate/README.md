A computer consists of billions of tiny switches. A few of them form a **gate**: it has inputs and an output,
and each of them is `0` (no voltage) or `1` (voltage).

In this chapter you build a circuit that can calculate, from a single kind of gate: **NAND**, "not and". Its
output is 0 only if both inputs are 1.

```text
a  b   nand(a, b)
0  0       1
0  1       1
1  0       1
1  1       0
```

### Your task

Write `not_gate`. It turns 0 into 1, and 1 into 0. Use nothing but `nand`. (An `if` would pass the tests, but
a circuit has no `if`.)
