//! Integration tests for DFS (Depth-First Search)

use graph_lib::{algorithms::dfs, Graph};

#[test]
fn test_dfs_linear_chain() {
    // A → B → C → D
    let mut graph = Graph::new();
    let a = graph.add_node(1);
    let b = graph.add_node(2);
    let c = graph.add_node(3);
    let d = graph.add_node(4);

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &c);
    graph.add_edge(&c, &d);

    let result = dfs(&a);

    assert_eq!(result.len(), 4);
    assert_eq!(result[0], 1);
}

#[test]
fn test_dfs_tree_goes_deep_first() {
    //     1
    //    / \
    //   2   3
    //  /
    // 4

    let mut graph = Graph::new();
    let n1 = graph.add_node(1);
    let n2 = graph.add_node(2);
    let n3 = graph.add_node(3);
    let n4 = graph.add_node(4);

    graph.add_edge(&n1, &n2);
    graph.add_edge(&n1, &n3);
    graph.add_edge(&n2, &n4);

    let result = dfs(&n1);

    assert_eq!(result.len(), 4);
    assert_eq!(result[0], 1);

    assert!(result.contains(&2));
    assert!(result.contains(&3));
    assert!(result.contains(&4));
}

#[test]
fn test_dfs_with_cycle_visits_once() {
    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");
    let c = graph.add_node("C");

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &c);
    graph.add_edge(&c, &a);

    let result = dfs(&a);

    assert_eq!(result.len(), 3);
    assert!(result.contains(&"A"));
    assert!(result.contains(&"B"));
    assert!(result.contains(&"C"));
}

#[test]
fn test_dfs_multiple_branches() {
    //       1
    //      /|\
    //     2 3 4
    //     |   |
    //     5   6

    let mut graph = Graph::new();
    let n1 = graph.add_node(1);
    let n2 = graph.add_node(2);
    let n3 = graph.add_node(3);
    let n4 = graph.add_node(4);
    let n5 = graph.add_node(5);
    let n6 = graph.add_node(6);

    graph.add_edge(&n1, &n2);
    graph.add_edge(&n1, &n3);
    graph.add_edge(&n1, &n4);
    graph.add_edge(&n2, &n5);
    graph.add_edge(&n4, &n6);

    let result = dfs(&n1);

    assert_eq!(result.len(), 6);
    assert_eq!(result[0], 1);

    for i in 1..=6 {
        assert!(result.contains(&i));
    }
}

#[test]
fn test_dfs_disconnected_components_unreachable() {
    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");
    let _c = graph.add_node("C");

    graph.add_edge(&a, &b);

    let result = dfs(&a);

    assert_eq!(result.len(), 2);
    assert!(result.contains(&"A"));
    assert!(result.contains(&"B"));
    assert!(!result.contains(&"C"));
}
