def orders_of(orders, customer):
    """Returns all orders of this customer."""
    #: begin
    return [order for order in orders if order.customer == customer]
    #: end
