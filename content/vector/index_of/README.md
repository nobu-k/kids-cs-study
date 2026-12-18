Is a value in the vector, and where? Nothing is known about the order of the elements, so
the only way to find out is to look at them one by one. This is called **linear search**.

```text
index    0   1   2   3
       [ 7 | 2 | 9 | 2 ]

index_of(2)  returns 1, the first position with a 2
index_of(5)  returns None
```

### Your task

Write `index_of`, which returns the position of the **first** element that is equal to the
given value, or `None` if there is none.

Elements can be read with the index operator: `self[i]`. In Rust, `value` is a reference, so
compare with `*value`. A position that was found is returned as `Some(i)`.

### Cost

O(n). If the value is missing, every element has to be checked. A sorted vector can be
searched much faster, as a later section shows.

### In standard libraries

Rust `iter().position(...)`, `contains` · C++ `std::find` · Python `index`, `in`
