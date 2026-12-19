The next sections need powers like 5 to the power of 1000, but only the **remainder** of a division. The power itself has 699
digits. Two ideas make it easy:

- Take the remainder after each multiplication. The result is the same, and all numbers stay small.
- Do not multiply 1000 times. **Square** the base and halve the exponent:

```text
3^13 mod 7

exponent   13 (odd)     6 (even)     3 (odd)      1 (odd)     0
base       3            2            4            2
result     1 -> 3       3            3*4 -> 5     5*2 -> 3    3
```

### Your task

Write `power_mod`. It returns the remainder of `base^exponent` divided by `modulus`.
