You want to cover a rectangular floor with square tiles that are as large as possible, without
cutting them. Their size is the **greatest common divisor** of both sides.

The program below tries all sizes, beginning with the shorter side:

```text
12 × 8:     8? does not divide 12.    7? no.    6? no.    5? no.    4? yes!
```

### First, watch it

Press **Run**. The last test has sides with 19 digits. Press **Stop** when you have seen enough.

### What has happened?

The data is tiny, only two numbers. But the loop runs up to `height` times, and with **one more
digit**, this is 10 times as many. So for the number of digits, the cost is exponential.

### The idea that saves it

It is 2,300 years old, and comes from **Euclid**. Put in the largest squares that fit, and look at the rest:

```text
1071 × 462     2 squares of 462, and a strip of 147 is left
 462 × 147     3 squares of 147, and a strip of 21 is left
 147 × 21      7 squares of 21, and nothing is left:  21 is the answer
```

A tile that fits into both sides also fits into the strip. So the strip and the shorter side have
the same answer as the whole floor.

### Your task

Write `largest_tile` with this idea. Three steps are enough for 1071 × 462. The old program needs
441.

### Cost

After two steps, the numbers are less than half as large. So the number of steps is **O(log n)**: at most
about 90 steps for 19 digits, instead of 6,000,000,000,000,000,000.

### In standard libraries

Python `math.gcd` · C++ `std::gcd`
