//! Breadth-First Search (BFS) algorithm
//!
//! BFS explores the graph level by level, visiting all neighbors
//! of a node before moving to the next level.

use crate::graph::NodeRef;
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;

type RawNodePtr<T> = *const std::cell::RefCell<crate::graph::Node<T>>;

/// Performs a breadth-first search starting from the given node
///
/// BFS visits nodes in order of their distance from the start node,
/// exploring all nodes at distance `k` before visiting nodes at distance `k+1`.
///
/// # Arguments
///
/// * `start` - The starting node for the BFS traversal
///
/// # Returns
///
/// A vector of node values in BFS order
///
/// # Algorithm
///
/// 1. Start with the initial node in a queue
/// 2. While the queue is not empty:
///    - Dequeue a node and visit it
///    - Enqueue all unvisited neighbors
/// 3. Return visited nodes in order
///
/// # Time Complexity
///
/// O(V + E) where V is the number of vertices and E is the number of edges
///
/// # Example
///
/// ```
/// use graph_lib::{Graph, algorithms::bfs};
///
/// let mut graph = Graph::new();
/// let a = graph.add_node("A");
/// let b = graph.add_node("B");
/// let c = graph.add_node("C");
///
/// graph.add_edge(&a, &b);
/// graph.add_edge(&b, &c);
///
/// let result = bfs(&a);
/// assert_eq!(result, vec!["A", "B", "C"]);
/// ```
///
/// # Properties
///
/// - Finds shortest path in unweighted graphs
/// - Visits nodes by levels (distance from start)
/// - Handles cycles correctly (visits each node once)
pub fn bfs<T: Clone>(start: &NodeRef<T>) -> Vec<T> {
    let mut result = Vec::new();
    let mut queue = VecDeque::new();
    let mut visited: HashSet<RawNodePtr<T>> = HashSet::new();
    let start_ptr = Rc::as_ptr(start);

    queue.push_back(Rc::clone(start));
    visited.insert(start_ptr);

    while let Some(current_rc) = queue.pop_front() {
        let current_node = current_rc.borrow();
        result.push(current_node.value.clone());

        for weak_neighbor in current_node.edges.iter() {
            if let Some(neighbor_rc) = weak_neighbor.upgrade() {
                let neighbor_ptr = Rc::as_ptr(&neighbor_rc);
                if !visited.contains(&neighbor_ptr) {
                    visited.insert(neighbor_ptr);
                    queue.push_back(neighbor_rc);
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
    fn test_bfs_simple() {
        let mut graph = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        graph.add_edge(&a, &b);

        let result = bfs(&a);
        assert_eq!(result.len(), 2);
    }
}
