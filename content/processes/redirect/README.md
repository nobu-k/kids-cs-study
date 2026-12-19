Programs read from the keyboard and print to the screen. But they do not notice if it is something else:

```text
sort < names.txt > sorted.txt

command   sort
input     names.txt       instead of the keyboard
output    sorted.txt      instead of the screen
```

The shell connects the files *before* it starts the program, and removes these words from the line. The program `sort` never sees them.

### Your task

Write `redirect`. It returns the words of the command, the file for the input, and the file for the output. If one is missing, it is `None`.

### Everything is a file

On Unix, files, keyboards, screens, and even connections to other computers are read and written in the same way. That is why this trick works with all
of them.
