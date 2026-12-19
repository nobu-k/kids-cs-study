The words are still a flat list. Which operation comes first? To answer this once and for all, the
calculator uses a **tree**. Each operation is a node, and its two sides are its children:

```text
2 * (3 + 4)                     2 * 3 + 4

      *                              +
     / \                            / \
    2   +                          *   4
       / \                        / \
      3   4                      2   3
```

The tree needs no brackets. What is deeper is calculated first.

Before you write the part that builds the tree, write the part that uses it. This way you know
exactly what the tree must look like.

### Model

There are three kinds of nodes: a **number**, a **name** (a variable), and an **operation** with a
left side, an operator and a right side. Open the folded code to see them.

### Your task

Write `evaluate`. It returns the value of an expression. `variables` contains the values of all
names, for example `{"x": 5}`.

- The value of a number is the number itself.
- The value of a name is in `variables`. If it is not there, report an error: in Python with `raise
  ValueError(f"unknown name {expression.name}")`, in Rust by returning `Err(format!("unknown name
  {name}"))`.
- The value of an operation depends on the values of its two sides. How do you get those? Once you have them,
  `calculate` knows the four operators. It is provided.
