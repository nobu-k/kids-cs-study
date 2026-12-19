### The problem

You have to read some books before an exam, and you want to read the same number of pages every day.
You never read two books on the same day: when a book is finished, the rest of the day is free.

With 30 pages per day, these books take 10 days:

```text
pages of the book:     30    110    70    60
days:                   1      4     3     2      =  10
```

The exam is in 8 days. How many pages per day are necessary **at least**?

### Your task

Write `pages_per_day`. It gets the number of pages of each book and the number of days, and returns
the smallest number of pages per day that is enough. There are at least as many days as books.

Some of the books are extremely long, so do not try out one number after the other.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

**Binary search**, although there is no sorted list. It works whenever the answers to a question look
like this: no, no, no, yes, yes, yes, ... You can search for the first "yes". Here the question is:
"are k pages per day enough?" Checking one number takes O(n) for n books, and for books with up to p
pages, only log p numbers are checked.

When you look for the smallest number that is enough, or the largest one that is possible, ask
yourself: if a number is enough, are all larger ones enough, too? Then you can use binary search.

</details>
