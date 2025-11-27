//! Shortest path finding algorithm
//!
//! Uses BFS to find the shortest path between two nodes in an unweighted graph.

use crate::graph::NodeRef;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

type RawNodePtr<T> = *const std::cell::RefCell<crate::graph::Node<T>>;

/// Finds the shortest path between two nodes using BFS
///
/// This algorithm finds the shortest path (minimum number of edges) between
/// the start and target nodes in an unweighted directed graph.
///
/// # Arguments
///
/// * `start` - The starting node
/// * `target` - The target node to reach
///
/// # Returns
///
/// - `Some(Vec<T>)` - The path from start to target (including both endpoints)
/// - `None` - If no path exists between start and target
///
/// # Algorithm
///
/// 1. Perform BFS from the start node
/// 2. Track the parent of each visited node
/// 3. When target is found, reconstruct the path by following parents backward
/// 4. Return the path from start to target
///
/// # Time Complexity
///
/// O(V + E) where V is the number of vertices and E is the number of edges
///
/// # Example
///
/// ```
/// use graph_lib::{Graph, algorithms::shortest_path};
///
/// let mut graph = Graph::new();
/// let a = graph.add_node("A");
/// let b = graph.add_node("B");
/// let c = graph.add_node("C");
///
/// graph.add_edge(&a, &b);
/// graph.add_edge(&b, &c);
///
/// // Find path from A to C
/// let path = shortest_path(&a, &c);
/// assert_eq!(path, Some(vec!["A", "B", "C"]));
///
/// // No path exists
/// let d = graph.add_node("D"); // Isolated node
/// assert_eq!(shortest_path(&a, &d), None);
/// ```
///
/// # Properties
///
/// - Finds the shortest path (minimum edges)
/// - Returns `None` if no path exists
/// - Path includes both start and target nodes
/// - For a path of length n, returns n+1 nodes
pub fn shortest_path<T: Clone>(start: &NodeRef<T>, target: &NodeRef<T>) -> Option<Vec<T>> {
    let mut parents: HashMap<RawNodePtr<T>, NodeRef<T>> = HashMap::new();
    let mut queue: VecDeque<NodeRef<T>> = VecDeque::new();
    let mut visited: HashSet<RawNodePtr<T>> = HashSet::new();

    let start_ptr = Rc::as_ptr(start);
    let target_ptr = Rc::as_ptr(target);

    queue.push_back(Rc::clone(start));
    visited.insert(start_ptr);
    let mut path_found = false;

    while let Some(current_rc) = queue.pop_front() {
        let current_ptr = Rc::as_ptr(&current_rc);

        if current_ptr == target_ptr {
            path_found = true;
            break;
        }

        let current_node = current_rc.borrow();

        for weak_neighbor in current_node.edges.iter() {
            if let Some(neighbor_rc) = weak_neighbor.upgrade() {
                let neighbor_ptr = Rc::as_ptr(&neighbor_rc);

                if !visited.contains(&neighbor_ptr) {
                    parents.insert(neighbor_ptr, Rc::clone(&current_rc));
                    visited.insert(neighbor_ptr);
                    queue.push_back(neighbor_rc);
                }
            }
        }
    }

    if !path_found {
        return None;
    }

    let mut path_rcs = VecDeque::new();
    let mut current_rc = Rc::clone(target);

    while Rc::as_ptr(&current_rc) != start_ptr {
        path_rcs.push_front(current_rc.borrow().value.clone());
        let parent_rc = parents.get(&Rc::as_ptr(&current_rc))?;
        current_rc = Rc::clone(parent_rc);
    }

    path_rcs.push_front(current_rc.borrow().value.clone());
    Some(path_rcs.into_iter().clone().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Graph;

    #[test]
    fn test_find_shortest_path_simple() {
        let mut graph = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        let c = graph.add_node(3);
        let d = graph.add_node(4);
        let e = graph.add_node(5);

        graph.add_edge(&a, &b);
        graph.add_edge(&b, &c);

        let f = graph.add_node(6);
        graph.add_edge(&a, &f);
        graph.add_edge(&f, &d);
        graph.add_edge(&d, &c);

        let result = shortest_path(&a, &c);

        assert!(result.is_some());
        assert_eq!(result.as_ref().unwrap().len(), 3);
        assert_eq!(result.unwrap(), vec![1, 2, 3], "A->B->C");

        let result_self = shortest_path(&a, &a);
        assert_eq!(result_self.unwrap(), vec![1]);

        let result_none = shortest_path(&c, &a);
        assert!(result_none.is_none(), "Not C->A");

        let result_unreachable = shortest_path(&a, &e);
        assert!(result_unreachable.is_none(), "Not A->E");
    }
}
