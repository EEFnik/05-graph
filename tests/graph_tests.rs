//! Integration tests for Graph

use graph_lib::Graph;

#[test]
fn test_new_graph_is_empty() {
    let graph: Graph<i32> = Graph::new();

    assert_eq!(graph.node_count(), 0);
    assert_eq!(graph.edge_count(), 0);
    assert!(graph.is_empty());
}

#[test]
fn test_add_multiple_nodes() {
    let mut graph = Graph::new();

    let a = graph.add_node("Alice");
    let b = graph.add_node("Bob");
    let c = graph.add_node("Charlie");

    assert_eq!(graph.node_count(), 3);
    assert!(!graph.is_empty());

    assert_ne!(std::rc::Rc::as_ptr(&a), std::rc::Rc::as_ptr(&b));
    assert_ne!(std::rc::Rc::as_ptr(&b), std::rc::Rc::as_ptr(&c));
}

#[test]
fn test_add_edges_updates_count() {
    let mut graph = Graph::new();
    let a = graph.add_node(1);
    let b = graph.add_node(2);
    let c = graph.add_node(3);

    assert_eq!(graph.edge_count(), 0);

    graph.add_edge(&a, &b);
    assert_eq!(graph.edge_count(), 1);

    graph.add_edge(&b, &c);
    assert_eq!(graph.edge_count(), 2);

    graph.add_edge(&c, &a);
    assert_eq!(graph.edge_count(), 3);

    graph.add_edge(&a, &c);
    assert_eq!(graph.edge_count(), 4);
}

#[test]
fn test_graph_with_different_types() {
    let mut int_graph = Graph::new();
    let _n1 = int_graph.add_node(42);
    let _n2 = int_graph.add_node(100);
    assert_eq!(int_graph.node_count(), 2);

    let mut str_graph = Graph::new();
    let _s1 = str_graph.add_node(String::from("Hello"));
    let _s2 = str_graph.add_node(String::from("World"));
    assert_eq!(str_graph.node_count(), 2);

    let mut tuple_graph = Graph::new();
    let _t1 = tuple_graph.add_node((1, "A"));
    let _t2 = tuple_graph.add_node((2, "B"));
    assert_eq!(tuple_graph.node_count(), 2);
}

#[test]
fn test_large_graph_performance() {
    let mut graph = Graph::new();
    let mut nodes = Vec::new();

    for i in 0..1000 {
        nodes.push(graph.add_node(i));
    }

    assert_eq!(graph.node_count(), 1000);

    for i in 0..999 {
        graph.add_edge(&nodes[i], &nodes[i + 1]);
    }

    assert_eq!(graph.edge_count(), 999);

    graph.add_edge(&nodes[999], &nodes[0]);

    assert_eq!(graph.edge_count(), 1000);
    assert!(graph.has_cycle());
}
