A key on a keyboard is a small piece of metal. When you press it, it bounces, and for some milliseconds, the contact goes on and off. The computer sees several presses:

```text
time (ms)   100  102  103  107           250  251
            ||   |    |    |             |    |
you         pressed once                 pressed once
```

Without a cure, you would get "hhhheelllo". The driver of the keyboard, a part of the operating system, ignores all signals that come too soon after one that counted. This is called
*debouncing*.

### Your task

Write `key_presses`. `times` are the times of all signals, sorted. Return the times of those that count: at least `quiet` milliseconds after the last one that counted.

### The same idea elsewhere

A web page waits until you stop typing before it searches. Otherwise, it would ask the server for each letter.
