Two programs can do the same, but one needs a second and the other one a year. This course is about
the difference. So the first question is: how do you tell how fast a program is?

Seconds are not a good answer. They depend on the computer, on the language, and on what else is
running. It is better to count **steps**, and to ask how their number grows with the amount of data,
which is usually called **n**.

### Your task

Write `largest`. It returns the largest number of a list, which has at least one number.

### Cost

However clever you are, you have to look at each number once. With twice as many numbers, there are
twice as many steps. This is written as **O(n)** and called *linear*. (Say "O of n".)

It does not matter whether a step consists of one operation or of three. 3n steps are O(n), too:
with twice as much data, it still takes twice as long. How *long* a step takes depends on the
computer. How the number of steps *grows* depends on your program.

Press **Measure** when the tests pass. The time for 5 different lengths should be close to a straight
line.
