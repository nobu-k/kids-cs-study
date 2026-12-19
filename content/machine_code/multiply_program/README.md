Our computer has no instruction for multiplication. Many early processors had none, either. But it has loops, so you can
write it yourself.

```text
address   0   1   2        3
          a   b   result   1
```

The result is 0 at the beginning. The 1 is there because `subtract` always needs an address.

### Your task

Write `multiply_program`. When the program stops, the address 2 must contain a · b. Neither number is negative. You may
change the `a` in the memory.
