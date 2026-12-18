A **map** finds the value that belongs to a key, like a dictionary: the key is a word, the value is
its translation. If you kept the entries in a vector, you would have to compare the key with one
entry after the other.

A **hash map** calculates where to look instead. It has several **buckets**, and the key alone
determines the bucket in which it belongs:

```text
key       hash       4 buckets
"cat" ->  98262 ->   98262 % 4 = 2

bucket 0   owl: 1
bucket 1
bucket 2   cat: 7
bucket 3   ant: 5, cow: 3
```

To find "cat", only the entries of bucket 2 have to be compared. When several keys share a bucket,
like "ant" and "cow", that is called a *collision*. It is normal, as long as there are not too many.

### Your task

Write the hash function (`_hash` in Python). It turns a text into a number by going through its
bytes from left to right. The hash begins with 0, and for each byte:

```text
new hash = hash * 31 + byte
```

For "cat", whose bytes are 99, 97 and 116, this gives 99, then 99 * 31 + 97 = 3166, and then 3166 *
31 + 116 = 98262.

The hash of a long text would get huge, so only the last 64 bits are kept. In Python, calculate `%
2**64` after each step. In Rust, use `u64` with `wrapping_mul` and `wrapping_add`, which drop the
other bits. `key.encode()` (Python) and `key.bytes()` (Rust) return the bytes.

### What makes a good hash function?

- The same key always gives the same number. Otherwise you would never find it again.
- The numbers are spread evenly, so that the buckets have about the same size.
- Similar keys give different numbers. Because of the multiplication, the *order* of the bytes
  matters: "ab" and "ba" have different hashes.

Java uses this formula for its strings. Python and Rust use more complex functions with a random
start value, so that nobody can prepare many keys for the same bucket on purpose.
