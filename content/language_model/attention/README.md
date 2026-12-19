Our model only sees the last word. But in "the owl sleeps because **it** is tired", the meaning of "it" depends on a word far away. So large models let each word look at
all others, and decide **which ones matter**.

For this, the model calculates lists of numbers for each word: a *question* ("I am looking for an animal"), a *key* ("I am an animal") and a *value* (what the word
means). The better a key fits the question, the more the value counts:

```text
word       key          question (3, 0)     chance     value
owl        (1, 0)       score 3             91 %       10
sleeps     (0, 1)       score 0              5 %       20
because    (0, 0)       score 0              5 %       30

result  =  0.91 · 10 + 0.05 · 20 + 0.05 · 30  ≈  11.4
```

### Your task

Write `attention`. It returns the average of the values, weighted with the chances. Use `chances` with the temperature 1.
