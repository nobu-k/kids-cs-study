To show a folder, all layers must be put together. This time, it is easier to go from the **bottom to the top**, and to do what each layer says:

```text
bottom   a, b, c        a b c
         b deleted      a   c
top      b, d           a b c d         b is there again
```

### Your task

Write `list_files`. It returns the sorted paths of all files that the container sees. The top layer is the first one in the list, as before.

### What happens when something is written?

The lower layers belong to many containers, so nobody may change them. The changed file is copied to the top layer. When the container is removed, its top layer goes, and everything in it is lost. That
is why databases in containers need a place outside.
