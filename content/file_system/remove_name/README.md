As names are only in the folders, a file can have **several** of them, even in different folders. No name is better than the others. Each inode counts its names:

```text
folder home     letter.txt: 9
folder backup   letter-2024.txt: 9

inode 9         2 names
```

If you delete `letter.txt`, only this name disappears. The content stays, because there is another way to it. It goes when the **last** name is removed. The call of the
operating system is therefore not called "delete", but *unlink*.

### Your task

Write `remove_name`. `counts` maps each file to the number of its names. Remove one name of the `file`. Return the new counts, without the file if it had no other name.

### You know this

It is reference counting, as in the topic Garbage collection.
