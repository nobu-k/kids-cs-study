Now translate the text into a program. This tool is called an **assembler**, and the language *assembly language*.

```text
again:
    load 0                 ("load", 0)
    jump_if_zero end       ("jump_if_zero", 3)
    jump again             ("jump", 0)
end:
    stop                   ("stop", 0)
```

A label may be used before its own line, like `end` here. That is why `find_labels` goes through the whole text first. It
has already done so: the labels are in the variable `labels`.

### Your task

Write the rest of `assemble`. It returns the list of instructions. An instruction without a second word gets the number 0.
