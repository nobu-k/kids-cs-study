The sign `|` is a **pipe**. It connects the output of one program with the input of the next one:

```text
grep GET | sort | uniq | head 10

lines  -->  [grep]  -->  [sort]  -->  [uniq]  -->  [head]  -->  screen
```

So four tiny programs, which know nothing about each other, answer the question: which pages have been visited? No single program could do this.

### Your task

Write `run_pipeline`. The commands are separated by `|`, and their words by spaces. Return what the last one prints.

### They run at the same time

In a real shell, all programs of a pipeline run **at once**, and the pipe between them has room for a few thousand letters. If it is full, the writer has to wait for the
reader. You know this as a queue with a limited size.
