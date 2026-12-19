def totals(orders: list[Order]) -> dict[int, int]:
    """Returns the sum of the prices for each customer."""
    #: begin
    result = {}
    for order in orders:
        result[order.customer] = result.get(order.customer, 0) + order.price
    return result
    #: end
