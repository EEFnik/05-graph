//! Integration tests for cycle detection

use graph_lib::Graph;

#[test]
fn test_no_cycle_linear_chain() {
    let mut graph = Graph::new();
    let a = graph.add_node(1);
    let b = graph.add_node(2);
    let c = graph.add_node(3);
    let d = graph.add_node(4);

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &c);
    graph.add_edge(&c, &d);

    assert!(!graph.has_cycle(), "Linear chain should not have a cycle");
}

#[test]
fn test_simple_cycle_two_nodes() {
    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &a);

    assert!(graph.has_cycle(), "Two-node cycle should be detected");
}

#[test]
fn test_cycle_in_complex_graph() {
    let mut graph = Graph::new();
    let a = graph.add_node(1);
    let b = graph.add_node(2);
    let c = graph.add_node(3);
    let d = graph.add_node(4);
    let e = graph.add_node(5);

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &c);
    graph.add_edge(&c, &d);
    graph.add_edge(&d, &e);
    graph.add_edge(&e, &c); // Создаёт цикл!

    assert!(graph.has_cycle(), "Cycle C→D→E→C should be detected");
}

#[test]
fn test_no_cycle_diamond_dag() {
    //   A
    //  / \
    // B   C
    //  \ /
    //   D

    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");
    let c = graph.add_node("C");
    let d = graph.add_node("D");

    graph.add_edge(&a, &b);
    graph.add_edge(&a, &c);
    graph.add_edge(&b, &d);
    graph.add_edge(&c, &d);

    assert!(
        !graph.has_cycle(),
        "Diamond DAG structure should not have a cycle"
    );
}

#[test]
fn test_self_loop_is_cycle() {
    let mut graph = Graph::new();
    let a = graph.add_node(42);

    graph.add_edge(&a, &a);

    assert!(graph.has_cycle(), "Self-loop should be detected as a cycle");
}
