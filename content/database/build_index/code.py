def build_index(orders: list[Order]) -> dict[int, list[int]]:
    """Returns the positions of the orders of each customer."""
    #: begin
    index = {}
    for position, order in enumerate(orders):
        index.setdefault(order.customer, []).append(position)
    return index
    #: end


def fast_orders_of(
    orders: list[Order], index: dict[int, list[int]], customer: int
) -> list[Order]:
    """Returns all orders of this customer, without reading the others."""
    return [orders[position] for position in index.get(customer, [])]
