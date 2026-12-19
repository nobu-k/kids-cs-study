The cup was there at 17:00, and gone at 18:00. The table `visit` knows when each person came to the museum and left it.

It is not enough to be there the whole hour or to come in this hour. Think about all the cases:

```text
              17:00                 18:00
                |                     |
     Elin  ---| |                     |          no
     Ada   -----|---------|           |          yes
     Caro       |     |--------|      |          yes
     Jaro  -----|---------------------|----      yes
     Hugo       |                     | |---     no
```

There is a short condition for all of them. Ask first who was **not** there.

### Your task

Return the names of all people who were in the museum at some time between 17:00 and 18:00.

### You will need it again

The same question comes up when two meetings need the same room, or two guests the same bed.
