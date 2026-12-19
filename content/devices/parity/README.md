Disks fail. A copy of everything protects the data, but doubles the price. There is a cheaper way, which protects any number of disks with **one** more. It stores the
"exclusive or" of all the others:

```text
disk A    0 1 1 0
disk B    1 1 0 0
parity    1 0 1 0        1 if the number of ones above is odd
```

This is called **RAID**. With 5 disks, only a fifth of the room is used for protection.

### Your task

Write `parity`. It gets the content of the disks as lists of numbers of the same length, and returns the content of the additional disk: all values at the same place,
combined with `^`.

### It is not a backup

If you delete a photo, it is gone from all disks at once. RAID helps against broken disks, not against mistakes.
