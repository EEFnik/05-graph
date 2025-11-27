//! Integration tests for shortest_path

use graph_lib::{algorithms::shortest_path, Graph};

#[test]
fn test_shortest_path_direct_edge() {
    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");

    graph.add_edge(&a, &b);

    let path = shortest_path(&a, &b);

    assert_eq!(path, Some(vec!["A", "B"]));
}

#[test]
fn test_shortest_path_chooses_shorter_route() {
    let mut graph = Graph::new();
    let a = graph.add_node(1);
    let b = graph.add_node(2);
    let c = graph.add_node(3);
    let d = graph.add_node(4);
    let e = graph.add_node(5);

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &d);
    graph.add_edge(&a, &c);
    graph.add_edge(&c, &e);
    graph.add_edge(&e, &d);

    let path = shortest_path(&a, &d);

    assert!(path.is_some());
    let path = path.unwrap();
    assert_eq!(path.len(), 3); // A → B → D
    assert_eq!(path[0], 1); // A
    assert_eq!(path[1], 2); // B
    assert_eq!(path[2], 4); // D
}

#[test]
fn test_shortest_path_no_route_exists() {
    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");
    let c = graph.add_node("C");
    let d = graph.add_node("D");

    graph.add_edge(&a, &b);
    graph.add_edge(&c, &d);

    let path = shortest_path(&a, &c);

    assert_eq!(path, None);
}

#[test]
fn test_shortest_path_to_self() {
    let mut graph = Graph::new();
    let a = graph.add_node(42);

    let path = shortest_path(&a, &a);

    assert_eq!(path, Some(vec![42]));
}

#[test]
fn test_shortest_path_complex_graph() {
    //     1
    //    / \
    //   2   3
    //  / \ / \
    // 4   5   6
    //      \ /
    //       7
    //
    // Shortest path 1 → 7:
    // Option 1: 1 → 3 → 5 → 7
    // Option 2: 1 → 3 → 6 → 7
    // Option 3: 1 → 2 → 5 → 7

    let mut graph = Graph::new();
    let n1 = graph.add_node(1);
    let n2 = graph.add_node(2);
    let n3 = graph.add_node(3);
    let n4 = graph.add_node(4);
    let n5 = graph.add_node(5);
    let n6 = graph.add_node(6);
    let n7 = graph.add_node(7);

    graph.add_edge(&n1, &n2);
    graph.add_edge(&n1, &n3);
    graph.add_edge(&n2, &n4);
    graph.add_edge(&n2, &n5);
    graph.add_edge(&n3, &n5);
    graph.add_edge(&n3, &n6);
    graph.add_edge(&n5, &n7);
    graph.add_edge(&n6, &n7);

    let path = shortest_path(&n1, &n7);

    assert!(path.is_some());
    let path = path.unwrap();

    assert_eq!(path.len(), 4);
    assert_eq!(path[0], 1);
    assert_eq!(path[3], 7);
}
