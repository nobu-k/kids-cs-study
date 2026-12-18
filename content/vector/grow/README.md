So far `push` relied on a provided method when all slots were in use. Now you write it.

A buffer cannot change its size. To get more room, the vector creates a larger buffer, moves
the elements over and uses the new buffer from then on:

```text
before   [ 7 | 2 | 9 | 5 ]                     length 4, capacity 4
grow()   [ 7 | 2 | 9 | 5 |   |   |   |   ]     length 4, capacity 8
```

### Your task

Write `grow` (`_grow` in Python), which **doubles** the capacity. The elements and the length
stay the same.

To create a buffer, use `RawArray(size)` in Python and `allocate(size)` in Rust.

### Why double?

Growing is slow, because it moves every element. The trick is to do it rarely. Compare two
ways to push 1000 elements, starting with a capacity of 4:

| Each time the vector is full | Times it grows | Elements moved |
|---|---|---|
| add 1 slot | 996 | 499,494 |
| double the slots | 8 | 1,020 |

With doubling, a `push` moves about one element *on average*, however long the vector gets.
This is called **amortized constant time**.

### In standard libraries

They all grow automatically, by a factor rather than by a fixed number of slots. Rust `reserve`
and C++ `reserve` make room in advance if you know how many elements will come.
