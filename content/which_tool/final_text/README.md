In this topic, nobody tells you which data structure or algorithm to use. That is how problems look
outside of a course. Above your code there is a toolbox with everything that the standard library
offers. Take from it what you need.

### The problem

A very simple text editor knows three kinds of commands:

- `undo` removes the last word of the text.
- `redo` brings back the word that was removed by the last `undo`.
- Every other command is a word, which is written at the end of the text.

```text
command     text
good        good
morning     good morning
undo        good
undo
redo        good
night       good night
redo        good night
```

The last `redo` does nothing. After something new has been written, there is nothing to bring back.
An `undo` without any words does nothing, either.

### Your task

Write `final_text`. It gets the list of commands and returns the list of words in the text at the
end.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

Two **stacks**. `undo` always concerns the newest word, and `redo` the one that was undone last.
Whenever the last thing has to come first, think of a stack. The "back" and "forward" buttons of a
browser work in the same way.

</details>
