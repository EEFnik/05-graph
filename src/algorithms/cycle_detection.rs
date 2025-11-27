//! Cycle detection algorithm
//!
//! Detects cycles in directed graphs using DFS with three-color marking.

use crate::graph::{Graph, NodeRef};
use std::collections::HashMap;
use std::rc::Rc;

type RawNodePtr<T> = *const std::cell::RefCell<crate::graph::Node<T>>;

/// Node colors used in cycle detection
///
/// The algorithm uses three colors to track the state of each node:
/// - **White**: Node has not been visited yet
/// - **Gray**: Node is currently being processed (in current DFS path)
/// - **Black**: Node and all its descendants have been fully processed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    /// Node has not been visited yet
    White,
    /// Node is currently being processed (in DFS path)
    Gray,
    /// Node has been fully processed
    Black,
}

/// Detects if the graph contains any cycles
///
/// This function uses Depth-First Search (DFS) with three-color marking
/// to detect cycles in a directed graph.
///
/// # Algorithm
///
/// The algorithm maintains three states (colors) for each node:
/// 1. **White** - Not yet visited
/// 2. **Gray** - Currently being explored (in current DFS path)
/// 3. **Black** - Fully explored (all descendants processed)
///
/// **Key Insight:** If we encounter an edge to a **Gray** node during DFS,
/// we've found a back edge, which means there's a cycle!
///
/// # Process
///
/// 1. Start with all nodes colored White
/// 2. For each unvisited (White) node:
///    - Mark it Gray (entering DFS)
///    - Recursively visit all neighbors
///    - If we find a Gray neighbor → **Cycle detected!**
///    - Mark it Black (exiting DFS)
/// 3. If we never find a Gray neighbor → No cycles
///
/// # Time Complexity
///
/// O(V + E) where V is vertices and E is edges
///
/// # Space Complexity
///
/// O(V) for the color map and recursion stack
///
/// # Example
///
/// ```rust
/// use graph_lib::Graph;
///
/// // Graph with cycle: A → B → C → A
/// let mut graph = Graph::new();
/// let a = graph.add_node(1);
/// let b = graph.add_node(2);
/// let c = graph.add_node(3);
///
/// graph.add_edge(&a, &b);
/// graph.add_edge(&b, &c);
/// graph.add_edge(&c, &a);  // Creates cycle!
///
/// assert!(graph.has_cycle());
/// ```
///
/// # Example (No Cycle)
///
/// ```rust
/// use graph_lib::Graph;
///
/// // DAG (Directed Acyclic Graph): A → B → C
/// let mut graph = Graph::new();
/// let a = graph.add_node(1);
/// let b = graph.add_node(2);
/// let c = graph.add_node(3);
///
/// graph.add_edge(&a, &b);
/// graph.add_edge(&b, &c);
///
/// assert!(!graph.has_cycle());
/// ```
///
/// # Why Three Colors?
///
/// - **White**: Haven't explored this node yet
/// - **Gray**: Currently exploring (this node is in our current path)
/// - **Black**: Done with this node (won't revisit)
///
/// When we see an edge to a **Gray** node, it means we're trying to go
/// back to a node that's still on our current path → **Back edge** → **Cycle!**
impl<T> Graph<T> {
    /// Checks if the graph contains any cycles
    ///
    /// Returns `true` if at least one cycle exists, `false` otherwise.
    ///
    /// # Example
    ///
    /// ```rust
    /// use graph_lib::Graph;
    ///
    /// let mut graph = Graph::new();
    /// let a = graph.add_node("A");
    /// let b = graph.add_node("B");
    ///
    /// graph.add_edge(&a, &b);
    /// assert!(!graph.has_cycle()); // No cycle
    ///
    /// graph.add_edge(&b, &a);
    /// assert!(graph.has_cycle()); // Cycle: A ⇄ B
    /// ```
    pub fn has_cycle(&self) -> bool {
        let mut colors: HashMap<RawNodePtr<T>, Color> = HashMap::new();

        // Initialize all nodes as White (unvisited)
        for node_rc in &self.nodes {
            colors.insert(Rc::as_ptr(node_rc), Color::White);
        }

        // Try DFS from each unvisited node
        for node_rc in &self.nodes {
            let node_ptr = Rc::as_ptr(node_rc);
            if colors[&node_ptr] == Color::White {
                if Self::dfs_cycle_check(node_rc, &mut colors) {
                    return true; // Cycle found!
                }
            }
        }

        false // No cycles found
    }

    /// Recursive DFS helper for cycle detection
    ///
    /// This function performs a depth-first search from the given node,
    /// tracking node colors to detect back edges (cycles).
    ///
    /// # Arguments
    ///
    /// * `node` - Current node being processed
    /// * `colors` - Map tracking the color (state) of each node
    ///
    /// # Returns
    ///
    /// `true` if a cycle is detected, `false` otherwise
    ///
    /// # Algorithm Steps
    ///
    /// 1. Mark current node as **Gray** (entering)
    /// 2. For each neighbor:
    ///    - If neighbor is **White**: Recursively explore it
    ///    - If neighbor is **Gray**: **Cycle found!** (back edge)
    ///    - If neighbor is **Black**: Already processed, skip
    /// 3. Mark current node as **Black** (exiting)
    /// 4. Return false (no cycle found in this path)
    fn dfs_cycle_check(node: &NodeRef<T>, colors: &mut HashMap<RawNodePtr<T>, Color>) -> bool {
        let node_ptr = Rc::as_ptr(node);

        // Mark as Gray (currently exploring)
        colors.insert(node_ptr, Color::Gray);

        let node_borrowed = node.borrow();

        // Check all neighbors
        for weak_neighbor in node_borrowed.edges.iter() {
            if let Some(neighbor_rc) = weak_neighbor.upgrade() {
                let neighbor_ptr = Rc::as_ptr(&neighbor_rc);
                let neighbor_color = colors[&neighbor_ptr];

                match neighbor_color {
                    Color::White => {
                        // Recursively explore unvisited neighbor
                        if Self::dfs_cycle_check(&neighbor_rc, colors) {
                            return true; // Cycle found in recursion
                        }
                    }
                    Color::Gray => {
                        // Gray neighbor = back edge = CYCLE!
                        return true;
                    }
                    Color::Black => {
                        // Already fully processed, skip
                    }
                }
            }
        }

        // Mark as Black (fully processed)
        colors.insert(node_ptr, Color::Black);

        false // No cycle found from this node
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_cycle() {
        let mut graph: Graph<i32> = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        graph.add_edge(&a, &b);

        assert!(!graph.has_cycle());
    }

    #[test]
    fn test_simple_cycle() {
        let mut graph: Graph<i32> = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);

        graph.add_edge(&a, &b);
        graph.add_edge(&b, &a);

        assert!(graph.has_cycle());
    }

    #[test]
    fn test_self_loop() {
        let mut graph: Graph<i32> = Graph::new();
        let a = graph.add_node(1);
        graph.add_edge(&a, &a);

        assert!(graph.has_cycle());
    }
}
