You type two words, and a fraction of a second later you see the ten best pages of billions. How is that possible? In this topic, you build such a
**search engine**.

It begins with words. Who searches for "whale" also wants to find "Whale!" So the texts are cut into words, without punctuation, and in small letters:

```text
"Call me Ishmael. Some years ago..."
call   me   ishmael   some   years   ago
```

### Your task

Write `words`. It returns the words of a text in small letters. A word consists of letters and digits. Everything else separates words.

### It is not always that easy

Is "don't" one word? Here, it becomes "don" and "t". And Japanese has no spaces at all, so that a search engine needs a dictionary.
