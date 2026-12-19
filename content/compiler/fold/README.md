In `x * (60 * 60)`, the product in brackets is always 3600. If it stands in a loop, the machine calculates it again and
again. The compiler can do it **once**, before the program runs:

```text
      *                  *
    /   \              /   \
   x     *      ->    x    3600
        / \
      60   60
```

This is called *constant folding*.

### Your task

Write `fold`. It returns a simpler tree with the same value: every operation between two numbers is replaced by its result.

The last test counts the steps of the machine for a loop, with and without your function.
