### The problem

A weather service wants to know for each period of 7 days in a row how hot the hottest day was. The
periods overlap: the first one is from day 1 to 7, the next one from day 2 to 8, and so on. With
periods of 3 days, it looks like this:

```text
temperatures:   21  25  19  18  22  20  17

                [ 25      ]
                    [ 25      ]
                        [ 22      ]
                            [ 22      ]
                                [ 22      ]
```

### Your task

Write `hottest`. It gets the temperatures and the length of the periods, and returns the highest
temperature of each period. There are at least as many temperatures as a period has days.

The weather service also asks for the hottest day within many years. So the time must not depend on the
length of the periods.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

A **deque**, in which the temperatures always get lower from the front to the back. It combines two
ideas: the window that moves on is a queue, as in `visits_in_last_hour`. And to drop everything that
can never win is what the stack in `next_greater` does, in the topic Stack. Each day enters and leaves
the deque once, so it takes O(n).

With a **heap**, it takes O(n log n): the hottest day is on top, and it is removed only when it has
left the period. This is easier to find, and almost as fast.

</details>
