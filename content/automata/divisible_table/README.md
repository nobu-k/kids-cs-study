Now you build the machine, and the program is provided. It reads a number in **binary**, from the left to the right, and says
whether it is divisible by 3. The number can be extremely long, but the machine cannot remember it.

What does it have to remember? Only the **remainder** so far. Each new digit doubles the number and adds the digit:

```text
read       1     1     0     1
number     1     3     6     13
remainder  1     0     0     1         13 is not divisible by 3
```

### Your task

Write `divisible_table`. It returns the table for the states `"0"`, `"1"` and `"2"` and the characters `"0"` and `"1"`. The
machine begins in `"0"` and says yes in `"0"`.
