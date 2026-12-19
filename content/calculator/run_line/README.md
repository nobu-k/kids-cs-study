All parts are there. Now put them together, and add one more thing: a line like `x = 2 + 3` stores a
value under a name.

```text
price = 20               20
tax = price * 0.19       3.8
price + tax              23.8
```

A list of such lines is already a small program.

### Your task

Write `run_line`. It runs one line and returns its value.

1. Split the line into words.
2. If the second word is `=`, the first word is the name of a variable. The expression begins after
   these two words.
3. Parse the expression. There must be no words left after it. Otherwise the line has a mistake,
   like `2 + 3 4`: raise a `ValueError`, or return an `Err` in Rust.
4. Evaluate the tree.
5. If there is a name, store the value in `variables`.

`variables` is a dictionary that the caller keeps, so the next line still knows the values.
