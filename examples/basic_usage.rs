use colored::*;
use graph_lib::{
    algorithms::{bfs, dfs, shortest_path},
    Graph,
};

fn main() {
    println!("{}", "=== Basic usage ===".blue());

    let mut graph = Graph::new();
    let a = graph.add_node("A");
    let b = graph.add_node("B");
    let c = graph.add_node("C");
    let d = graph.add_node("D");
    let e = graph.add_node("E");

    graph.add_edge(&a, &b);
    graph.add_edge(&b, &c);

    let f = graph.add_node("F");
    graph.add_edge(&a, &f);
    graph.add_edge(&f, &d);
    graph.add_edge(&d, &c);
    graph.add_edge(&f, &e);

    println!(
        "{} {} {}",
        "Graph created with".cyan(),
        graph.node_count().to_string().cyan(),
        "nodes".cyan()
    );

    let traversal_bfs = bfs(&b);
    println!("{} {:?}", "BFS traversal:".blue(), traversal_bfs);

    let traversal_dfs = dfs(&a);
    println!("{} {:?}", "DFS traversal:".green(), traversal_dfs);

    let traversal_short = shortest_path(&a, &e);
    println!(
        "{} {:?}",
        "Shortest path between 'A' and 'E':\n".purple(),
        traversal_short
    );

    graph.has_cycle();
}
