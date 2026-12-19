Two concerts, and each visitor has a customer number. How many people have been at **both**?

The program below is correct, and it looks harmless: a single loop, and a question with `in`
(`contains` in Rust).

### First, watch it

Press **Run**. The table shows how long it takes for small concerts, and then for a festival with a
million visitors (8 million in Rust). When you have seen enough, press **Stop**. (Rust programs are
stopped after 10 seconds anyway.)

Compare the times in the table: the number of visitors doubles from row to row. What happens to the time?

### What has happened?

There is a second loop, and you cannot see it. A list does not know where its elements are. To answer
`visitor in second`, it has to look at them one by one, up to a million times. And this happens for every
single visitor of the first concert:

```text
1,000 visitors:          1,000 ·     1,000  =          1 million steps       no problem
1,000,000 visitors:  1,000,000 · 1,000,000  =  1,000,000 million steps       more than an hour
```

This is O(n²). Twice as many visitors take **four times** as long, a thousand times as many take **a
million times** as long. That is what makes it so dangerous: with the small lists that you try at home,
everything is fine. The trouble begins when the program is a success.

### Your task

Make `visited_both` fast. You may keep the loop, but the question inside of it must not need a loop of its
own. Each visitor is in a list at most once.

### Cost

O(n): each number is stored once and looked up once.

### You will meet this again

This is the most common reason for slow programs in real life. So whenever you see `in`, `index`, `count`,
`remove` or `contains` inside of a loop, ask: is that a list?
