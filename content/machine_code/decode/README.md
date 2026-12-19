In a real computer, the program is in the memory as well, next to the data. But the memory contains only numbers. So every
instruction becomes a number, too. For our computer, this is easy:

```text
NAMES:    0 stop    1 set    2 load    3 store    4 print    ...

("store", 7)   ->   3 · 100 + 7   =   307
```

The processor has to **decode** the number again before it can execute the instruction.

This idea has changed the world. The first computers had to be rewired for every new task. Since the program is just
data, the same machine can be a calculator today and a game tomorrow.

### Your task

`encode` is provided. Write `decode`, which does the opposite.
