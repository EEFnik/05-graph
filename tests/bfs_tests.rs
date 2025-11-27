//! Integration tests for BFS (Breadth-First Search)

use graph_lib::{algorithms::bfs, Graph};

#[test]
fn test_bfs_linear_chain() {
    // A → B → C → D
    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");
    let c = graph.add_node("C");
    let d = graph.add_node("D");

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &c);
    graph.add_edge(&c, &d);

    let result = bfs(&a);
    assert_eq!(result, vec!["A", "B", "C", "D"]);
}

#[test]
fn test_bfs_tree_by_levels() {
    //     1 (level 0)
    //    / \
    //   2   3 (level 1)
    //  / \
    // 4   5 (level 2)

    let mut graph = Graph::new();
    let n1 = graph.add_node(1);
    let n2 = graph.add_node(2);
    let n3 = graph.add_node(3);
    let n4 = graph.add_node(4);
    let n5 = graph.add_node(5);

    graph.add_edge(&n1, &n2);
    graph.add_edge(&n1, &n3);
    graph.add_edge(&n2, &n4);
    graph.add_edge(&n2, &n5);

    let result = bfs(&n1);

    assert_eq!(result.len(), 5);
    assert_eq!(result[0], 1);

    assert!(result[1] == 2 || result[1] == 3);
    assert!(result[2] == 2 || result[2] == 3);
    assert_ne!(result[1], result[2]);

    assert!(result[3] == 4 || result[3] == 5);
    assert!(result[4] == 4 || result[4] == 5);
}

#[test]
fn test_bfs_with_cycle_no_infinite_loop() {
    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");
    let c = graph.add_node("C");

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &c);
    graph.add_edge(&c, &a);

    let result = bfs(&a);

    assert_eq!(result.len(), 3);
    assert!(result.contains(&"A"));
    assert!(result.contains(&"B"));
    assert!(result.contains(&"C"));
}

#[test]
fn test_bfs_diamond_structure() {
    //   A
    //  / \
    // B   C
    //  \ /
    //   D

    let mut graph = Graph::new();
    let a = graph.add_node(1);
    let b = graph.add_node(2);
    let c = graph.add_node(3);
    let d = graph.add_node(4);

    graph.add_edge(&a, &b);
    graph.add_edge(&a, &c);
    graph.add_edge(&b, &d);
    graph.add_edge(&c, &d);

    let result = bfs(&a);

    assert_eq!(result.len(), 4);
    assert_eq!(result[0], 1);

    assert!(result[1] == 2 || result[1] == 3);
    assert!(result[2] == 2 || result[2] == 3);

    assert_eq!(result[3], 4);
}

#[test]
fn test_bfs_single_node_isolated() {
    let mut graph = Graph::new();
    let node = graph.add_node(42);

    let result = bfs(&node);

    assert_eq!(result.len(), 1);
    assert_eq!(result[0], 42);
}
