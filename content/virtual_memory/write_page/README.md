On Unix, a process starts another one by making a **copy of itself**. With 2 GB of memory, that would take long. But nothing is copied at first. Both tables lead to the **same** frames:

```text
               page 0   page 1
process A      7        8
process B      7        8           the same frames

B writes to page 1:
process A      7        8
process B      7        9           now B has its own copy of this page
```

As long as everybody only reads, nobody notices. Only when somebody **writes** to a shared page, this one page is copied. This is called *copy on write*.

### Your task

Write `write_page`. `tables[p][i]` is the frame of the page `i` of the process `p`. Return the tables after `process` has written to `page`.

### Where else?

Snapshots of disks, containers, and strings in some languages use the same trick.
