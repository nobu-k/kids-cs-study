A palindrome reads the same in both directions: *level*, *noon*, *racecar*. How do you check this with
recursion? What is the smaller problem?

```text
r a c e c a r       the ends are equal, so look at the rest
  a c e c a         equal
    c e c           equal
      e             one letter: a palindrome
```

A text is a palindrome if its first and its last letter are equal **and** the letters in between are a
palindrome.

### Your task

Write `is_palindrome`. Think about the easy cases first. There is more than one: what happens to a text
with an even number of letters, such as *noon*? And when is the answer "no"?

### Cost

There are n / 2 calls. But `letters[1:-1]` in Python **copies** the letters in between, so all calls
together take O(n²). The slice in Rust only refers to the same letters, and the whole check takes O(n).
In Python, you could pass two positions instead of a shorter text. Then nothing is copied.
