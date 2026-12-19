Computers calculate with two digits only, 0 and 1. These **binary numbers** work like ours, but after 1 comes 10
already. So there are four sums of two digits:

```text
0 + 0 =  0
0 + 1 =  1
1 + 0 =  1
1 + 1 = 10      write 0, carry 1
```

### Your task

Write `add_bits`. It returns two bits: the **digit** that you write down, and the **carry** that goes to the next
column. This circuit is called a *half adder*.
