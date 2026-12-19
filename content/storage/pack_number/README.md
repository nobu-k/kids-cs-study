A number takes four bytes, even if it is only 5. That is a pity, because most numbers are small. How can a number say itself how long it is?

Use only **seven bits** of each byte for the number. The eighth bit, worth 128, means: **another byte follows**.

```text
5      5                         one byte
300    300 = 2 · 128 + 44
       44 + 128 = 172   2        two bytes: the last seven bits come first
```

So numbers up to 127 need one byte, those up to 16,383 need two, and so on.

### Your task

Write `pack_number`. It returns the bytes of the number.

### Where it is used

It is called a *varint*. You find it in SQLite, in many file formats, and in most messages between large websites.
