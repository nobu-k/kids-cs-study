If a process ends and its children are still running, they are called **orphans**. Each process needs a parent, because somebody has to ask for its result at the
end. So the first process, with the number 1, adopts them:

```text
1                          1
+- 20 terminal             +- 31 download
   +- 31 download          (20 has ended)
```

Server programs use this on purpose. They start a child and end themselves at once. The child is adopted, and goes on in the background, without a terminal.

### Your task

Write `end_process`. It returns the new map from each process to its parent, without the process that has ended.
