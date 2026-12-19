```text
function square(x) {
    result = x * x
}
x = 5
print square(3) + x        prints 14, not 12
```

The function changes `x` to 3, but outside, `x` must still be 5. So each call gets **new variables**, with only the
parameters in them. When the function ends, the old ones come back. Our language has no `return`: the result of a function
is simply what its variable `result` contains at the end.

### Your task

Write the rest of `call`. The first lines find the function and evaluate the arguments.

Recursion works, too. Nothing more is needed for it: the variables of the waiting calls are kept in the local variables of
*your* function.
