#: baseline Customer(id, name) and Order(customer, price)
from bisect import bisect_left
from collections import namedtuple

# Two tables. Each row of them is one of these objects.
Customer = namedtuple("Customer", "id name")
Order = namedtuple("Order", "customer price")  # `customer` is the id of a customer.


#: sections
