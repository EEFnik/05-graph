//! Depth-First Search (DFS) algorithm
//!
//! DFS explores the graph by going as deep as possible along each branch
//! before backtracking.

use crate::graph::NodeRef;
use std::collections::HashSet;
use std::rc::Rc;

type RawNodePtr<T> = *const std::cell::RefCell<crate::graph::Node<T>>;

/// Performs a depth-first search starting from the given node
///
/// DFS explores as far as possible along each branch before backtracking.
/// This is an iterative implementation using an explicit stack.
///
/// # Arguments
///
/// * `start` - The starting node for the DFS traversal
///
/// # Returns
///
/// A vector of node values in DFS order
///
/// # Algorithm
///
/// 1. Start with the initial node on a stack
/// 2. While the stack is not empty:
///    - Pop a node and visit it
///    - Push all unvisited neighbors onto the stack
/// 3. Return visited nodes in order
///
/// # Time Complexity
///
/// O(V + E) where V is the number of vertices and E is the number of edges
///
/// # Example
///
/// ```
/// use graph_lib::{Graph, algorithms::dfs};
///
/// let mut graph = Graph::new();
/// let a = graph.add_node(1);
/// let b = graph.add_node(2);
/// let c = graph.add_node(3);
///
/// graph.add_edge(&a, &b);
/// graph.add_edge(&b, &c);
///
/// let result = dfs(&a);
/// assert_eq!(result.len(), 3);
/// assert_eq!(result[0], 1); // Starts with A
/// ```
///
/// # Properties
///
/// - Explores deeply before exploring broadly
/// - Uses a stack (LIFO) data structure
/// - Handles cycles correctly (visits each node once)
/// - Useful for topological sorting and cycle detection
pub fn dfs<T: Clone>(start: &NodeRef<T>) -> Vec<T> {
    let mut result = Vec::new();
    let mut stack: Vec<NodeRef<T>> = Vec::new();
    let mut visited: HashSet<RawNodePtr<T>> = HashSet::new();
    let start_ptr = Rc::as_ptr(start);

    stack.push(Rc::clone(start));
    visited.insert(start_ptr);

    while let Some(current_rc) = stack.pop() {
        let current_node = current_rc.borrow();
        result.push(current_node.value.clone());

        for weak_neighbor in current_node.edges.iter() {
            if let Some(neighbor_rc) = weak_neighbor.upgrade() {
                let neighbor_ptr = Rc::as_ptr(&neighbor_rc);

                if !visited.contains(&neighbor_ptr) {
                    visited.insert(neighbor_ptr);
                    stack.push(neighbor_rc);
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Graph;

    #[test]
    fn test_dfs_simple() {
        let mut graph = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        graph.add_edge(&a, &b);

        let result = dfs(&a);
        assert_eq!(result.len(), 2);
    }
}
