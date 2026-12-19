In the chapter about recursion, you have calculated a power with very few multiplications:

```text
base^n  =  half · half           if n is even, with half = base^(n / 2)
base^n  =  half · half · base    if n is odd
base^0  =  1
```

Now write the same in your own language. These are all its features:

```text
x = 1 + 2 * 3                        if x > 1 { ... } else { ... }
print x                              while x > 1 { ... }
function f(a, b) { result = a * b }
```

### Your task

Return a program that contains the function `power(base, n)`. It prints nothing. The tests add a `print` after it.
