This is the easiest step: replace each letter by its code, and join the codes without anything
between them.

```text
codes   a: 0   b: 110   r: 111   c: 100   d: 101

a   b    r    a  c    a  d    a  b    r    a
0   110  111  0  100  0  101  0  110  111  0      23 bits
```

With 8 bits for each letter, "abracadabra" would need 88 bits.

### Your task

Write `encode`. It returns a text of the characters `0` and `1`. A real program would store eight of
them in one byte, but this way you can see what happens.
