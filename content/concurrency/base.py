#: provided Import: Counter, which counts equal values
from collections import Counter


#: baseline STEPS: what each thread does
# Each thread adds 1 to a shared counter. For a processor, these are three steps.
STEPS = ["read", "add", "write"]


#: sections
