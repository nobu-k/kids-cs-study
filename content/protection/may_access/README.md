Somebody wants to open a file. The operating system looks at **one** of the three groups of bits: the first one that fits.

```text
mode 640 = rw- r-- ---       owner ana, group team

ana           is the owner          rw-      may read and write
ben in team   is in the group       r--      may read
cem           is somebody else      ---      nothing
```

Each program runs with the rights of the user who has started it. So a program cannot do more than you can.

### Your task

Write `may_access`. `file` is a tuple of the mode, the owner and the group. `wish` is 4 for reading, 2 for writing and 1 for executing.

### A strange case

With the mode 077, the owner may do nothing, but everybody else may do everything! The first group that fits decides, even if it is the worst one.
