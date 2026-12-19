The function below is the recursion that you know. **It is correct.** Press **Run**: the last test wants
to know the number of ways for 90 steps. Wait as long as you like, and then press **Stop**.

Why does it take so long? Count how many times it asks for 2 steps, only to climb 5:

```text
5 ── 4 ── 3 ── 2
│    │    └─── 1
│    └─── 2
└─── 3 ── 2
     └─── 1
```

For 90 steps, it makes 9 quintillion calls. But there are only **91 different questions**!

### The idea

Write each answer down, and never calculate it again. The list of the answers is called a **memo**: a hash
map with the question as the key. This method is **memoization**.

### Your task

The hash map `memo` is empty at first, and all calls share it. Add two things:

1. Before you calculate: if the answer is in the memo, return it.
2. After you have calculated: store the answer in the memo, then return it.

### Cost

Each question is calculated only once: O(n). For 90 steps, 179 calls are enough.

### When it works

The answer must depend on nothing but the parameters. Otherwise, the memo would return old answers that are
not right anymore.

### In standard libraries

In Python, the line `@functools.cache` above a function does all of this. It is good to know what it does.
