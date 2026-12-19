Programmers spend a lot of time with code that is nearly right. In this chapter you do not write
functions, but repair them. Each section contains a complete function with **one mistake**, and
shows you one way to track a mistake down.

### The program

`largest` returns the largest number of a list. Press **Run**. Some tests pass, others fail.

### The method: read before you change

It is tempting to change something at once and to try again. Do not do it. First read the message of
the failing test. It has three parts:

- **What was called?** Look at the input. What is special about it, compared with the tests that
  pass?
- **What came out?** Where could this value come from? Is it even in the list?
- **What was expected?**

Then make a guess that explains **all** results, the good ones and the bad ones. Only then change
the code.

### Your task

Find the mistake and correct it. One small change is enough.
