Julius Caesar encrypted his letters by moving each letter of the alphabet by three places:

```text
attack at dawn   ->   dwwdfn dw gdzq          a -> d, t -> w, ...
```

After `z`, it goes on with `a`. Who knows the **key**, the 3, can move the letters back.

### Your task

Write `shift_text`. It moves all letters from `a` to `z` and leaves all other characters as they are. The shift is between 0 and
25. To decrypt a text, use the shift `26 - key`.

**A warning for the whole chapter:** you will learn the ideas here. But never use cryptography that you have written yourself
for real secrets. Use a well-known library.
