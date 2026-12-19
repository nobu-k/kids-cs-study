//: include ../shared/settings.rs

//: baseline Customer { id, name } and Order { customer, price }
use std::collections::{BTreeMap, HashMap};

/// A row of the table with the customers.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Customer {
    id: u32,
    name: &'static str,
}

/// A row of the table with the orders.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Order {
    /// The id of the customer.
    customer: u32,
    price: u32,
}

//: sections
