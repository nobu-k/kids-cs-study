A **stack** is like a pile of plates: you put a plate on top, and you take one from the top. The
element that was added last is the first to leave.

```text
push(7)  push(2)  push(9)  pop()
                  | 9 |    returns 9
         | 2 |    | 2 |    | 2 |
| 7 |    | 7 |    | 7 |    | 7 |
```

A stack is a vector that only lets you touch its end. You have already written `push` and `pop`
for a vector, so here the stack is provided, based on the vector of the standard library. This
topic is about what stacks are good for: things that have to be finished in reverse order.

### Your task

Editors and compilers check whether the brackets in a program match:

```text
f(a[1], {2})   yes
f(a[1)]        no, [ is closed by )
f(a            no, ( is never closed
a)             no, ) was never opened
```

Write `brackets_match`. The bracket that was opened last must be closed first, so a stack can
remember which brackets are still open. Think about what it means if the stack is empty too
early, and if it is not empty at the end.

### In standard libraries

Rust `Vec` · C++ `std::stack` · Python `list`
