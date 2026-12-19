Is a number in a list, and where? If you know nothing about the order of the numbers, there is only one
way to find out: look at them one by one. This is called **linear search**.

```text
position   0   1   2   3
         [ 7 | 2 | 9 | 2 ]

linear_search(numbers, 2)  returns 1, the first position with a 2
linear_search(numbers, 5)  returns None
```

### Your task

Write `linear_search`. It returns the **first** position of the wanted number, or `None` if it is not
there. In Rust, a position that was found is returned as `Some(position)`.

### Cost

O(n). With luck, the first number is the right one. But if the number is missing, you have to look at all
of them before you know it.

### In standard libraries

Rust `iter().position(...)`, `contains` · C++ `std::find` · Python `index`, `in`
