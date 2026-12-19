With locks, transactions wait for each other. Sometimes in a circle:

```text
1 has x, wants y       waits for 2
2 has y, wants x       waits for 1
3 wants x              waits for 1
```

1 and 2 will wait forever: a **deadlock**. In a program, this is a disaster. A database has a way out, because each transaction can be **undone**. So it
chooses a victim, undoes it, and the others go on. The victim tries it again later.

3 is also waiting, but it is not part of the circle. To undo it would help nobody.

### Your task

Write `find_victim`. `waits` maps each waiting transaction to the one that it waits for. Return the **youngest** transaction, the one with the greatest
number, that is part of a circle. If there is none, return `None`.
