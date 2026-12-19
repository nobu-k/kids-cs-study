A token is always a text, also `1815`. But the table contains the **number** 1815, and a number is never equal to a text. So the value has to be
read:

```text
token        value
1815         the number 1815
'Emma'       the text Emma, without the quotation marks
'1815'       the text 1815
```

### Your task

Write `read_value`. Tokens with quotation marks become texts, all others become numbers.

### Why it matters

As texts, `'9'` is greater than `'10'`, because the first letters are compared first. Databases where numbers were stored as texts sort them like this,
and their users wonder why.
