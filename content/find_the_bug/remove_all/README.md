`remove_all` removes a value from a list, every time it occurs. With `[1, 2, 3]` and the value 2 it
works. With `[2, 2, 2]`, something stays in the list.

### The method: print the steps

If you cannot see the mistake by reading, let the program tell you what it does. Print the important
variables in each round of the loop:

```text
print(i, numbers)                  in Python
println!("{i} {numbers:?}");       in Rust
```

Before you press Run, write down what **you** expect in each line. Then compare. The first line that
is different from your expectation is close to the mistake.

### Your task

Add such a line at the beginning of the loop. Find the mistake, correct it, and remove the line
again.
