### The problem

A museum writes down the time of each visit, in minutes since the morning. When somebody enters, a
display shows how many people have come in the last hour:

```text
time of the visit:      5    20    50    64    65    130
in the last hour:       1     2     3     4     4      1
```

The last hour means: less than 60 minutes ago. At 64, the visit at 5 is 59 minutes old and still
counts. At 65, it does not.

### Your task

Write `visits_in_last_hour`. It gets the times, which are in ascending order, and returns the number
for each of them. The new visit itself counts, too.

It is a popular museum. The last test has thousands of visits within an hour, and wants the answer
within a second.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

A **queue**. Each visit enters it once and leaves it once, so all numbers together take O(n), no
matter how many visits there are per hour.

You do not even need to store the queue separately, because the list of times contains it already:
remember the position of the first visit that still counts, and move it forward. This is known as a
**sliding window** or as **two pointers**.

Servers use this method to notice that somebody sends too many requests per minute.

</details>
