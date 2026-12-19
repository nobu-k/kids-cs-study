Your browser and a web server have never met. How do they agree on a key if everybody can listen? This was long thought to be
impossible. The solution from 1976 uses two public numbers, `P` and `G`:

```text
Alice                                        Bob
chooses a secret a = 6                       chooses a secret b = 15
sends A = G^a mod P = 8       ------->
                              <-------       sends B = G^b mod P = 19

key = B^a mod P = 2                          key = A^b mod P = 2         (with P = 23, G = 5)
```

Both get the same key, because (G^b)^a and (G^a)^b are the same number. Who only hears 8 and 19 cannot calculate it.

### Your task

`public_number` is provided. Write `shared_key`: the key, calculated from the number that the **other** one has sent, and your own
secret.
