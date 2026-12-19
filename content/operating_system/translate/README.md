Today, every program believes that it has the whole memory for itself, beginning at address 0. These addresses are not real.
The memory is divided into **frames** of the same size, and the program's addresses into **pages**. A **page table**
says in which frame a page is:

```text
page size 100          page table     address 207 is at place 7 of page 2

page 0   ->  frame 4                  page 2 is in frame 9
page 1   ->  frame 1                  so the real address is 907
page 2   ->  frame 9
```

A large program does not need one large hole anymore. Any free frames will do.

### Your task

Write `translate`. It returns the real address. If the page is not in the table, the program is not allowed to use this
address, or its data is on the disk: return `None`. This is called a *page fault*.

(Real pages have 4096 bytes. Then the page is simply the first bits of the address.)
