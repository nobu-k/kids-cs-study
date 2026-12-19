Better texts need **chance**. But not every word should be equally likely: if "fox" follows twice as often as "river", it should also be chosen twice as often.

For this, put the counts side by side, like pieces of a ruler:

```text
fox: 2     river: 1     forest: 3

0    1    2    3    4    5
[  fox   ][riv][   forest   ]
```

Then roll a number from 0 to 5. The word at this place is chosen: 0 and 1 are "fox", 2 is "river", and 3 to 5 are "forest".

### Your task

Write `choose`. It gets the pairs of words and counts, and the number that was rolled. It returns the word at this place.
