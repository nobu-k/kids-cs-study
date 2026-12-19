A radio station plays songs, each with a number. What is the longest time without a repetition? More
exactly: how long is the longest part of the list in which all songs are different?

```text
songs:     1   2   3   1   4   3   5

         [ 1   2   3 ]                  1 comes again, so the first 1 has to leave
             [ 2   3   1   4 ]          3 comes again, so 2 and 3 have to leave
                     [ 1   4   3   5 ]  the end: the longest part has 4 songs
```

You could start at each position and go on until a song is repeated. But then you look at the same songs
again and again. Instead, keep a **window** and change only its ends: a new song enters on the right, and
old ones leave on the left until everything is different again.

This is called a **sliding window**. It is useful whenever you look for the best *contiguous* part, and a
part can only get worse when it gets longer.

### Your task

Write `longest_unique`. It returns the length of the longest part without a repetition. A set is a good
way to remember what is in the window.

### Cost

O(n). There is a loop inside of a loop, but count for each **song** what happens to it: it enters the
window once, and it leaves at most once.
