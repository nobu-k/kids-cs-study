Two concerts, and each visitor has a customer number. How many people have been at **both**?

The program below is correct, and it looks harmless: a single loop, and a question with `in`
(`contains` in Rust).

### First, watch it

Press **Run**. The table shows the times for small concerts, and then for a festival with a million
visitors (8 million in Rust). Press **Stop** when you have seen enough.

The number of visitors doubles from row to row. What happens to the time?

### What has happened?

There is a second loop that you cannot see. To answer `visitor in second`, the list has to look at
its elements one by one. And this happens for every single visitor:

```text
1,000 visitors:          1,000 ·     1,000  =          1 million steps       no problem
1,000,000 visitors:  1,000,000 · 1,000,000  =  1,000,000 million steps       more than an hour
```

This is O(n²). With the small lists that you try at home, everything is fine. The trouble begins
when the program is a success.

### Your task

Make `visited_both` fast. You may keep the loop, but the question inside of it must not need a loop of its
own. Each visitor is in a list at most once.

### Cost

O(n): each number is stored once and looked up once.

### You will meet this again

This is the most common reason for slow programs in real life. So whenever you see `in`, `index`, `count`,
`remove` or `contains` inside of a loop, ask: is that a list?
