`mark_cells` creates a grid of zeros and writes a 1 into some cells. It is the beginning of many
games. The loop is so simple that there is hardly room for a mistake. And yet the grid is wrong.

### The method: draw the data

A test message shows a grid as a long list of lists. That is hard to read. Print it so that you can
**see** it, one row in each line:

```text
for row in grid:                    in Python, before the last line
    print(*row)

for row in &grid {                  in Rust, before the last line
    println!("{row:?}");
}
```

Now look for a pattern. Is a single cell wrong, a whole row, a whole column, or everything? Each of
them points to a different cause.

### Your task

Find the mistake and correct it. Python and Rust have different mistakes here, but they are related.
