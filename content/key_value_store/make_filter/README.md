To find out that a key does not exist, the store has to look into every table. A **Bloom filter** saves most of these ways. It is a row of bits, all
`False` at first. For each key of the table, three bits are set. The provided function `positions_of` calculates which ones.

```text
ant    positions 0, 1, 4       x x . . x . . . . .
bee    positions 5, 6, 7       x x . . x x x x . .
```

Later, ask for `hen` with the positions 1, 2 and 3. The bit 2 is not set. So `hen` was **never** added, and the store need not read the table.

### Your task

Write `make_filter`. It returns `size` bits. Those of all keys are set.

### How much room?

About ten bits per key are enough, no matter how long the keys are.
