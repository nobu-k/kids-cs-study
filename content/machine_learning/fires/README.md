A nerve cell in your brain gets signals from many others. Some of them excite it, others calm it down. If there is enough excitement, it **fires**.

An artificial **neuron** copies this very roughly. Each input has a **weight**, and there is one more number, the **bias**:

```text
Shall I go for a walk?         weight      today
the sun is shining             2           1
a friend is coming along       3           0
it is raining                  -5          0
bias                           -1

sum = 2·1 + 3·0 - 5·0 - 1 = 1, which is greater than 0:  yes!
```

### Your task

Write `fires`. It returns 1 if the sum of everything is greater than 0, and 0 otherwise.
