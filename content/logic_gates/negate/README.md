There is no sign for "minus" in a circuit. But think of the last section: if a carry gets lost, large numbers start
again at 0. With 4 bits, 15 + 1 is 0. So 15 behaves like **−1**!

```text
1111 + 0001 = 0000      so  1111  is the same as -1
1110 + 0010 = 0000      so  1110  is the same as -2
```

To get −n, turn all bits of n around, and add 1. It works because a number and its turned bits add up to 1111, so
one more is 0.

```text
 5   =  0101
        1010      turned around
-5   =  1011      plus 1
```

### Your task

Write `negate` for a list of bits. Then `a - b` is just `add_numbers(a, negate(b))`, and the same circuit can add and
subtract. This is called *two's complement*.
