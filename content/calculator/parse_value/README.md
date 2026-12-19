Now the list of words becomes a tree. This is called **parsing**. The tree grows from its leaves, so begin with
them. A leaf is made of a single word:

```text
"3.5"      ->   a Number with the value 3.5
"price"    ->   a Name
"*"        ->   a mistake: no value can begin like this
```

What should a program do if the input makes no sense? It should **stop and say why**, and not go on with a
guess. In Python, raise a `ValueError` with a short explanation. In Rust, return an `Err` with one. The caller
can show it to the person who has typed the line.

### Your task

Write `parse_value`. It gets one word, and returns a `Number` or a `Name`. Every other word is a mistake.
