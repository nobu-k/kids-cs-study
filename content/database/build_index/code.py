def build_index(orders):
    """Returns the positions of the orders of each customer."""
    #: begin
    index = {}
    for position, order in enumerate(orders):
        index.setdefault(order.customer, []).append(position)
    return index
    #: end


def fast_orders_of(orders, index, customer):
    """Returns all orders of this customer, without reading the others."""
    return [orders[position] for position in index.get(customer, [])]
