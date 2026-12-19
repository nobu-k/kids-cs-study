**AND** is 1 only if both inputs are 1:

```text
a  b   and
0  0    0
0  1    0
1  0    0
1  1    1
```

The output of a gate can be the input of the next one. In code, this is a call inside another call.

### Your task

Write `and_gate`. Use the gates that you have: `nand` and `not_gate`.
