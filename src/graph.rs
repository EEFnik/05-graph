//! Graph data structures
//!
//! This module contains the core graph structures: `Graph<T>` and `Node<T>`.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Type alias for a node reference using `Rc<RefCell<Node<T>>>`
pub type NodeRef<T> = Rc<RefCell<Node<T>>>;

/// Type alias for a weak node reference using `Weak<RefCell<Node<T>>>`
pub type WeakNodeRef<T> = Weak<RefCell<Node<T>>>;

/// A node in the graph
///
/// Each node contains a value of type `T` and a list of outgoing edges
/// represented as weak references to other nodes.
///
/// # Memory Management
///
/// Edges use `Weak` references to prevent reference cycles and memory leaks.
pub struct Node<T> {
    pub value: T,
    pub edges: Vec<WeakNodeRef<T>>,
}

impl<T> Node<T> {
    /// Creates a new node with the given value
    ///
    /// # Arguments
    ///
    /// * `value` - The value to store in the node
    ///
    /// # Example
    ///
    /// ```
    /// use graph_lib::graph::Node;
    ///
    /// let node = Node::new(42);
    /// assert_eq!(node.value, 42);
    /// assert_eq!(node.edges.len(), 0);
    /// ```
    pub fn new(value: T) -> Self {
        Node {
            value,
            edges: Vec::new(),
        }
    }
}

/// A directed graph containing nodes of type `T`
///
/// The graph owns all nodes via `Rc<RefCell<Node<T>>>`, providing
/// shared ownership while allowing interior mutability.
///
/// # Memory Safety
///
/// - Nodes are owned by the `Graph` via strong `Rc` references
/// - Edges between nodes use `Weak` references
/// - This prevents memory leaks even when cycles exist in the graph
///
/// # Example
///
/// ```
/// use graph_lib::Graph;
///
/// let mut graph = Graph::new();
/// let a = graph.add_node("A");
/// let b = graph.add_node("B");
///
/// graph.add_edge(&a, &b);
///
/// assert_eq!(graph.node_count(), 2);
/// ```
pub struct Graph<T> {
    pub nodes: Vec<NodeRef<T>>,
}

impl<T> Graph<T> {
    /// Creates a new empty graph
    ///
    /// # Example
    ///
    /// ```
    /// use graph_lib::Graph;
    ///
    /// let graph: Graph<i32> = Graph::new();
    /// assert_eq!(graph.node_count(), 0);
    /// ```
    pub fn new() -> Self {
        Graph { nodes: Vec::new() }
    }

    /// Adds a new node to the graph with the given value
    ///
    /// # Arguments
    ///
    /// * `value` - The value to store in the new node
    ///
    /// # Returns
    ///
    /// A reference to the newly created node (`Rc<RefCell<Node<T>>>`)
    ///
    /// # Example
    ///
    /// ```
    /// use graph_lib::Graph;
    ///
    /// let mut graph = Graph::new();
    /// let node = graph.add_node(42);
    ///
    /// assert_eq!(graph.node_count(), 1);
    /// assert_eq!(node.borrow().value, 42);
    /// ```
    pub fn add_node(&mut self, value: T) -> NodeRef<T> {
        let node = Rc::new(RefCell::new(Node::new(value)));
        self.nodes.push(Rc::clone(&node));
        node
    }

    /// Adds a directed edge from `from` node to `to` node
    ///
    /// # Arguments
    ///
    /// * `from` - The source node
    /// * `to` - The destination node
    ///
    /// # Example
    ///
    /// ```
    /// use graph_lib::Graph;
    ///
    /// let mut graph = Graph::new();
    /// let a = graph.add_node("A");
    /// let b = graph.add_node("B");
    ///
    /// graph.add_edge(&a, &b);
    /// assert_eq!(graph.edge_count(), 1);
    /// ```
    pub fn add_edge(&self, from: &NodeRef<T>, to: &NodeRef<T>) {
        from.borrow_mut().edges.push(Rc::downgrade(to));
    }

    /// Returns the number of nodes in the graph
    ///
    /// # Example
    ///
    /// ```
    /// use graph_lib::Graph;
    ///
    /// let mut graph = Graph::new();
    /// assert_eq!(graph.node_count(), 0);
    ///
    /// graph.add_node(1);
    /// graph.add_node(2);
    /// assert_eq!(graph.node_count(), 2);
    /// ```
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

impl<T> Default for Graph<T> {
    /// Creates an empty graph (same as `Graph::new()`)
    fn default() -> Self {
        Self::new()
    }
}
