The power fails while the store writes a line. Now the last line is only half there: `set name An`. Was it `Ana`, or `Anton`? The store would read
a wrong value, and nobody would notice.

So each record begins with the **length** of its text:

```text
11:set size 10       11 letters: fine
12:set name An       only 11 letters, but there should be 12: damaged
```

### Your task

Write `intact_records`. It returns the texts, without the lengths, of all records up to the first damaged one.

### In practice

Real databases use a **checksum** besides the length. It also notices when a letter has changed. You have written one in the topic Network.
