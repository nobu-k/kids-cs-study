Sometimes you want to know which element is next without taking it out yet, for example to decide
whether it can be handled already. `peek` returns the element at the front and changes nothing.

```text
slot      0   1   2   3
        [ 5 |   | 2 | 9 ]     front 2, length 3:  peek() returns 2
```

### Your task

Write `peek`. The comment in the code says what to do if the queue is empty.

In Rust, `peek` returns a *reference*, because the element stays in the queue. `as_ref()` turns a
slot into an `Option` with a reference to its element, without moving the element out.

### In standard libraries

Rust `VecDeque::front` · C++ `std::queue::front` · Python `d[0]`
