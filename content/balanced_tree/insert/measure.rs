/// Adds `value` as in a search tree that does not care about its height.
fn insert_without_rebalancing(tree: &mut BalancedTree<usize>, value: usize) {
    let mut link = &mut tree.root;
    while let Some(node) = link {
        link = if value < node.value {
            &mut node.left
        } else {
            &mut node.right
        };
    }
    *link = Some(Box::new(Node {
        value,
        left: None,
        right: None,
        height: 1,
    }));
}

fn balanced(count: usize) -> std::time::Duration {
    time_of(|| {
        let mut tree = BalancedTree::new();
        for value in 0..count {
            tree.insert(value);
        }
        tree
    })
}

fn not_balanced(count: usize) -> std::time::Duration {
    time_of(|| {
        let mut tree = BalancedTree::new();
        for value in 0..count {
            insert_without_rebalancing(&mut tree, value);
        }
        tree
    })
}

fn measure_all() {
    measure(
        "Inserting 0 to n - 1 in ascending order",
        "n",
        &[250, 500, 1000, 1500, 2000],
        &[
            ("with rebalancing", balanced),
            ("without rebalancing", not_balanced),
        ],
    );
}
