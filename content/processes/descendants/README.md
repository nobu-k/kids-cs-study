A running program is called a **process**, and has a number. Each process is started by another one, its parent. So all processes of a computer are one large
tree. At the top is the number 1, which the operating system starts itself:

```text
1 init
+- 20 terminal
|  +- 31 shell
|     +- 45 python
+- 22 browser
   +- 60 tab
```

When you close the terminal, the shell and Python have to end as well: the whole branch.

### Your task

Write `descendants`. `parents` maps each process to its parent. Return the process itself and all processes below it, sorted. A child always has a greater
number than its parent.

### Try it yourself

On Linux and macOS, `pstree` shows this tree. On Windows, the task manager does.
