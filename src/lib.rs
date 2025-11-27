//! # Graph Library
//!
//! A library for working with directed graphs and traversal algorithms.
//!
//! ## Features
//!
//! - **Data Structures:** `Graph<T>` and `Node<T>` using `Rc<RefCell<>>`
//! - **BFS (Breadth-First Search)** - level-order traversal, shortest path finding
//! - **DFS (Depth-First Search)** - depth-first traversal
//! - **Shortest Path** - find shortest path between vertices
//! - **Cycle Detection** - detect cycles in directed graphs
//! - **Utilities:** graph statistics, DOT format export (GraphViz)
//!
//! ## Architecture
//!
//! The graph uses smart pointers for memory management:
//! - `Rc<RefCell<Node<T>>>` for shared ownership of nodes
//! - `Weak<RefCell<Node<T>>>` for edges (prevents reference cycles)
//!
//! This guarantees no memory leaks even when cycles exist in the graph.
//!
//! ## Quick Start
//!
//! ```rust
//! use graph_lib::{Graph, algorithms::{bfs, dfs, shortest_path}};
//!
//! // Create a graph
//! let mut graph = Graph::new();
//!
//! // Add nodes
//! let a = graph.add_node("A");
//! let b = graph.add_node("B");
//! let c = graph.add_node("C");
//!
//! // Add edges: A → B → C
//! graph.add_edge(&a, &b);
//! graph.add_edge(&b, &c);
//!
//! // BFS traversal
//! let result = bfs(&a);
//! assert_eq!(result, vec!["A", "B", "C"]);
//!
//! // Find shortest path
//! let path = shortest_path(&a, &c);
//! assert_eq!(path, Some(vec!["A", "B", "C"]));
//!
//! // Check for cycles
//! assert!(!graph.has_cycle());
//! ```
//!
//! ## Memory Safety
//!
//! The library uses `Weak` references for edges to prevent memory leaks:
//!
//! ```rust
//! use graph_lib::Graph;
//!
//! let mut graph = Graph::new();
//! let a = graph.add_node(1);
//! let b = graph.add_node(2);
//!
//! // Create a cycle: A → B → A
//! graph.add_edge(&a, &b);
//! graph.add_edge(&b, &a);
//!
//! // No memory leak! Graph owns nodes via Rc, edges use Weak
//! assert!(graph.has_cycle());
//! // When graph is dropped, all nodes are properly cleaned up
//! ```

pub mod algorithms;
pub mod graph;
pub mod utils;

pub use algorithms::{bfs, cycle_detection, dfs, shortest_path};
pub use graph::{Graph, Node};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_graph() {
        let graph: Graph<i32> = Graph::new();
        assert_eq!(graph.node_count(), 0)
    }
}
