The disk is full. Which folder is to blame? The size of a folder is not stored anywhere. It has to be added up: all files in it, and all folders in it, and
all folders in these folders.

```text
home  ......................... 5120
+- notes.txt   20
+- photos  ................... 5100
   +- cat.png   4000
   +- old .................... 1100
      +- dog.png   1100
```

### Your task

Write `total_size`. `folders` maps the name of each folder to the names in it, and `sizes` each file to its size. Each name is there only once.

### Why it is so slow

A program that shows the sizes has to visit every single file. That is why "calculating size..." can take minutes, although the numbers are added up in no time.
