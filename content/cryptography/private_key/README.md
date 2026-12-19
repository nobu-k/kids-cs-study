With **RSA**, Bob has two keys. The *public* one is for everybody. Who wants to send him something uses it to encrypt. But only the
*private* one can decrypt it, and Bob never shows it to anybody.

```text
p = 61,  q = 53                     two primes, which stay secret
n = 61 · 53 = 3233                  public
E = 17                              public
d = 2753                            private

encrypt 65:    65^17   mod 3233  =  2790
decrypt 2790:  2790^2753 mod 3233  =  65
```

The private number `d` has to satisfy one condition: `E · d` divided by `(p - 1) · (q - 1)` has the remainder **1**.

### Your task

Write `private_key`. It returns the smallest `d` with this property. Simply try all numbers. (For real keys there is a faster
way, but only if you know `p` and `q`.)
