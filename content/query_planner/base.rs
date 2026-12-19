//: include ../shared/settings.rs

//: provided order_cost: the rows between the joins, and orders: all orders
/// Returns how many rows there are after all joins in this order together.
fn order_cost(sizes: &[u64], shrink: &[Vec<u64>], order: &[usize]) -> u64 {
    let mut rows = sizes[order[0]];
    let mut cost = 0;
    for i in 1..order.len() {
        rows *= sizes[order[i]];
        for &other in &order[..i] {
            rows /= shrink[order[i]][other];
        }
        cost += rows;
    }
    cost
}

/// Returns all orders of the numbers below `count`, sorted.
fn orders(count: usize) -> Vec<Vec<usize>> {
    let mut all = vec![vec![]];
    for _ in 0..count {
        let longer = |order: &Vec<usize>| {
            let order = order.clone();
            let free = (0..count).filter(|i| !order.contains(i)).collect::<Vec<_>>();
            free.into_iter().map(move |i| [&order[..], &[i]].concat())
        };
        all = all.iter().flat_map(longer).collect();
    }
    all
}

//: sections
