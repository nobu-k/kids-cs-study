Two programs use the address 5000 at the same time, and do not disturb each other. How? The addresses of a program are **virtual**. The processor translates each
of them into a real one, using a table. To keep the table small, it translates whole **pages** of 4096 bytes.

So an address consists of two parts. Only the first one is translated:

```text
address 8195  =  2 · 4096 + 3         page 2, offset 3

binary        10 000000000011
              |_| |__________|
             page    offset            4096 is 2 to the power of 12: the last 12 bits
```

### Your task

Write `split_address`. It returns the page and the offset. The size of a page is `2 ** bits`.

### Why a power of two?

Because then no division is necessary. The processor does this several times for **each** instruction, and cutting bits takes no time at all.
