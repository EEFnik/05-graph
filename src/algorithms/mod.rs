//! Graph traversal and analysis algorithms
//!
//! This module provides implementations of common graph algorithms:
//!
//! - **BFS** - Breadth-First Search for level-order traversal
//! - **DFS** - Depth-First Search for deep exploration
//! - **Shortest Path** - Find the shortest path between two nodes
//! - **Cycle Detection** - Detect if the graph contains cycles
//!
//! # Example
//!
//! ```
//! use graph_lib::{Graph, algorithms::{bfs, dfs, shortest_path}};
//!
//! let mut graph = Graph::new();
//! let a = graph.add_node(1);
//! let b = graph.add_node(2);
//! let c = graph.add_node(3);
//!
//! graph.add_edge(&a, &b);
//! graph.add_edge(&b, &c);
//!
//! // BFS traversal
//! assert_eq!(bfs(&a), vec![1, 2, 3]);
//!
//! // DFS traversal
//! assert_eq!(dfs(&a), vec![1, 2, 3]);
//!
//! // Shortest path
//! assert_eq!(shortest_path(&a, &c), Some(vec![1, 2, 3]));
//!
//! // No cycle in this graph
//! assert!(!graph.has_cycle());
//! ```

pub mod bfs;
pub mod cycle_detection;
pub mod dfs;
pub mod shortest_path;

// Re-exports for convenience
pub use bfs::bfs;
pub use dfs::dfs;
pub use shortest_path::shortest_path;
