`gcd` calculates the greatest common divisor: the largest number that divides both `a` and `b`. It
uses an idea that Euclid wrote down 2300 years ago: the greatest common divisor of a and b is the
same as that of b and the rest of a divided by b.

```text
gcd(18, 12)  =  gcd(12, 18 % 12)  =  gcd(12, 6)  =  gcd(6, 12 % 6)  =  gcd(6, 0)  =  6
```

The formula is right. But the program returns 12.

### The method: a table of variables

When several variables change in a loop, make a table with one column for each of them. Write a new
line for **each statement**, not only for each round:

```text
statement      a     b
(start)        18    12
a = b          ?     ?
b = a % b      ?     ?
```

### Your task

Complete the table. Then find the mistake and correct it.
