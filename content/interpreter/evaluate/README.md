In this chapter, you build a programming language. Its programs look like this:

```text
x = 3
while x > 0 {
    print x * x
    x = x - 1
}
```

You already know the first half of the work from the calculator: the text becomes a **tree**. That part is provided. You
write the second half, the **interpreter**. It walks through the tree and does what it says.

It begins with the **expressions**. The tree of `x * x + 1` is:

```text
        +
      /   \
     *     1
    / \
   x   x
```

### Your task

Write `evaluate`. It returns the value of an expression. The current values of the variables are in `state.variables`. Open
the first folded part to see what the trees consist of.
