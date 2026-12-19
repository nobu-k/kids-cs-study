The disk B is broken. Combine all the others, and it is back:

```text
disk A    0 1 1 0
parity    1 0 1 0
A ^ P     1 1 0 0    = disk B
```

Why? The parity is `A ^ B`. So `A ^ P` is `A ^ A ^ B`. And `A ^ A` is always 0, so that only `B` remains. It does not matter which disk has failed.

### Your task

Write `rebuild`. One of the `disks` is `None`. The last one is the parity. Return the content of the missing disk.

### A race

To fill a new disk, all the others must be read completely, which takes many hours. If a second one fails in this time, everything is lost. So large systems protect their data with two
or more additional disks.
