The name of a file is not in its inode. It is in the **folder**: a folder is a file whose content is a list of names and numbers.

```text
/home/notes.txt

folder 0 (root)      home: 4     etc: 2
folder 4             notes.txt: 9     photos: 6

0 --home--> 4 --notes.txt--> 9        the file has the number 9
```

So the path is followed step by step, and each step means reading a folder. No wonder that the operating system keeps the results in a cache.

### Your task

Write `look_up`. `folders` maps the number of each folder to its content: names and numbers. The path begins at the folder 0. Return the number of the file or folder, or `None` if it
does not exist. The path `/` is the folder 0 itself.
