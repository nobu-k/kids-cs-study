So far, a loop would have been just as good. Here, recursion shows its strength.

A folder contains files and folders, and these contain files and folders, and so on. How large is
everything together?

```text
folder
├── 3
├── folder
│   ├── 10
│   └── folder
│       └── 4
└── 5                     total_size = 3 + 10 + 4 + 5 = 22
```

You do not know how deep the folders are inside each other, so you cannot write one loop for each
level. But you need not know. The data has the same form on each level, and so does the function:

- The size of a **file** is known. That is the easy case.
- The size of a **folder** is the sum of the sizes of what is in it.

In Python, a file is a number, and a folder is a list: the picture is `[3, [10, [4]], 5]`. The type
`Item` says that an item is one or the other.

### Your task

Write `total_size`. It uses a loop **and** recursion: the loop goes through the items of one folder, and
the recursion goes into them. Is an empty folder a special case?

### Cost

O(n) for n files and folders, because each of them is looked at once.

### You will meet this again

Data that contains data of its own kind is a **tree**. Web pages, programs, and the search trees in the
part "Trees and graphs" are built like this. The functions for them look like `total_size`.
