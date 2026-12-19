`delete *.txt` deletes all text files. But the program `delete` does not know anything about the star. The **shell** replaces the pattern by all names that fit,
before it starts the program:

```text
files       notes.txt   photo.png   todo.txt

you type    delete *.txt
it runs     delete notes.txt todo.txt
```

So the star works in the same way with every program.

### Your task

Write `fits`. The pattern contains at most one `*`, which stands for any letters, or none at all. Without a star, the name must be equal.

### More stars

With several stars, it becomes more difficult, because there are many ways to divide the name. You have solved a similar problem in the topic Automata.
