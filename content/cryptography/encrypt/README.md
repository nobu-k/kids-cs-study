Computers do not encrypt letters, but bits. The best tool for this is **XOR**, which you know from the logic gates: a 1 in the
key turns the bit around, and a 0 leaves it.

```text
message     1 1 0 0
key         1 0 1 0
encrypted   0 1 1 0         the same once more:    0 1 1 0  ^  1 0 1 0  =  1 1 0 0
```

So the same function encrypts **and** decrypts. If the key is random and as long as the message, nobody can break it, not
even with the fastest computer of the future. But you may use each key only **once**!

### Your task

Write `encrypt`, for lists of bits.

The tests encrypt a picture. The last one uses the same key for two pictures. Look what happens.
