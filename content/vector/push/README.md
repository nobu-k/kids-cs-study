A **vector** is an array whose length can change. Most languages have one in the
standard library: `Vec` in Rust, `std::vector` in C++, `list` in Python. In this topic
you build your own, one method per section.

Memory comes in blocks of a fixed size. So a vector keeps its elements in a block that may
be larger than necessary, and remembers how much of it is in use:

- the **buffer** has a fixed number of slots, the *capacity* of the vector;
- the **length** is the number of elements. They fill the first slots, without gaps.

```text
index      0   1   2   3
buffer   [ 7 | 2 | 9 |   ]     length 3, capacity 4
```

The code below already has a constructor, the length and the index operator. Read it
first: every later section builds on it.

### Your task

Write `push`, which adds an element after the last one:

```text
before   [ 7 | 2 | 9 |   ]     length 3
push(5)  [ 7 | 2 | 9 | 5 ]     length 4
```

If all slots are in use, there is no room for the new element. In that case, call `grow`
first (`_grow` in Python). It replaces the buffer with a larger one. It is provided for now;
you will write it yourself in a later section.

In Rust, a slot is an `Option`: store `Some(value)`.

Press **Run** to test your code. Unfold *Tests* to see what is checked.

### In standard libraries

Rust `Vec::push` · C++ `push_back` · Python `append`
