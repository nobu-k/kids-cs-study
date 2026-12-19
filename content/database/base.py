#: baseline Customer(id, name) and Order(customer, price)
from bisect import bisect_left
from typing import Any, NamedTuple


# Two tables. Each row of them is one of these objects.
class Customer(NamedTuple):
    id: int
    name: str


class Order(NamedTuple):
    customer: int  # The id of a customer.
    price: int


#: sections
