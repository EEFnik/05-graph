//! Extrnal functions
//!
//! Contains utility functions for:
//! - Counting edges
//! - Getting information about graph vertices
//! - Graph visualization
//! - Export to DOT format (GraphViz)

use crate::graph::{Graph, NodeRef};
use colored::*;
use std::fmt::Display;

impl<T> Graph<T> {
    pub fn edge_count(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| node.borrow().edges.len())
            .sum()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn isolated_nodes_count(&self) -> usize {
        self.nodes
            .iter()
            .filter(|nodes| nodes.borrow().edges.is_empty())
            .count()
    }
}

pub fn get_neighbors<T>(node: &NodeRef<T>) -> Vec<NodeRef<T>> {
    node.borrow()
        .edges
        .iter()
        .filter_map(|weak_edge| weak_edge.upgrade())
        .collect()
}

pub fn out_degree<T>(node: &NodeRef<T>) -> usize {
    node.borrow().edges.len()
}

impl<T: Display> Graph<T> {
    pub fn print_graph(&self) {
        println!("{}", "=== Graph Structure ===".bold().cyan());
        println!(
            "{} vertices, {} edges\n",
            self.node_count().to_string().yellow(),
            self.edge_count().to_string().yellow()
        );

        for (i, node_rc) in self.nodes.iter().enumerate() {
            let node = node_rc.borrow();
            print!("{} {}: ", "Node".green(), i);
            print!("{}", node.value.to_string().cyan().bold());

            let neighbors: Vec<String> = node
                .edges
                .iter()
                .filter_map(|weak| weak.upgrade())
                .map(|n| n.borrow().value.to_string())
                .collect();
            if neighbors.is_empty() {
                println!(" (no edges)");
            } else {
                println!(" -> {}", neighbors.join(", ").yellow());
            }
        }

        println!("{}", "======================".cyan());
    }
}

impl<T: Display + Clone> Graph<T> {
    pub fn to_dot(&self, graph_name: &str) -> String {
        let mut result = String::new();

        result.push_str(&format!("digraph {} {{\n", graph_name));
        result.push_str("   rankdir=LR;\n");
        result.push_str("   node [shape=circle, style=filled, fillcolor=lightblue]\n\n");

        use std::collections::HashMap;
        use std::rc::Rc;

        let mut node_ids: HashMap<*const std::cell::RefCell<crate::graph::Node<T>>, usize> =
            HashMap::new();

        for (i, node_rc) in self.nodes.iter().enumerate() {
            let node_ptr = Rc::as_ptr(node_rc);
            node_ids.insert(node_ptr, i);
        }

        result.push_str("    // Vertices\n");
        for (i, node_rc) in self.nodes.iter().enumerate() {
            let node = node_rc.borrow();
            result.push_str(&format!("    {} [label=\"{}\"];\n", i, node.value));
        }
        result.push('\n');

        result.push_str("    // Edges\n");
        for node_rc in self.nodes.iter() {
            let node_ptr = Rc::as_ptr(node_rc);
            let from_id = node_ids[&node_ptr];

            let node = node_rc.borrow();
            for weak_edge in node.edges.iter() {
                if let Some(neighbor_rc) = weak_edge.upgrade() {
                    let neighbor_ptr = Rc::as_ptr(&neighbor_rc);
                    let to_id = node_ids[&neighbor_ptr];
                    result.push_str(&format!("    {} -> {};\n", from_id, to_id));
                }
            }
        }

        result.push_str("}\n");
        result
    }

    pub fn save_dot(&self, filename: &str, graph_name: &str) -> std::io::Result<()> {
        use std::fs::File;
        use std::io::Write;

        let dot_content = self.to_dot(graph_name);
        let mut file = File::create(filename)?;
        file.write_all(dot_content.as_bytes())?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct GraphStats {
    pub vertices: usize,
    pub edges: usize,
    pub isolated_nodes: usize,
    pub max_out_degree: usize,
    pub min_out_degree: usize,
    pub avg_out_degree: f64,
}

impl<T> Graph<T> {
    pub fn get_stats(&self) -> GraphStats {
        let vertices = self.node_count();
        let edges = self.edge_count();
        let isolated_nodes = self.isolated_nodes_count();

        let degrees: Vec<usize> = self
            .nodes
            .iter()
            .map(|node| node.borrow().edges.len())
            .collect();

        let max_out_degree = degrees.iter().max().copied().unwrap_or(0);
        let min_out_degree = degrees.iter().min().copied().unwrap_or(0);
        let avg_out_degree = if vertices > 0 {
            edges as f64 / vertices as f64
        } else {
            0.0
        };

        GraphStats {
            vertices,
            edges,
            isolated_nodes,
            max_out_degree,
            min_out_degree,
            avg_out_degree,
        }
    }

    pub fn print_stats(&self) {
        let stats = self.get_stats();

        println!("{}", "=== Graph Statistics ===".bold().cyan());
        println!("{} {}", "Vertices:".green(), stats.vertices);
        println!("{} {}", "Edges:".green(), stats.edges);
        println!("{} {}", "Isolated nodes:".green(), stats.isolated_nodes);
        println!("{} {}", "Max out-degree:".green(), stats.max_out_degree);
        println!("{} {}", "Min out-degree:".green(), stats.min_out_degree);
        println!("{} {:.2}", "Avg out-degree:".green(), stats.avg_out_degree);
        println!("{}", "========================".cyan());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edge_count() {
        let mut graph = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        let c = graph.add_node(3);

        assert_eq!(graph.edge_count(), 0);

        graph.add_edge(&a, &b);
        assert_eq!(graph.edge_count(), 1);

        graph.add_edge(&b, &c);
        assert_eq!(graph.edge_count(), 2);

        graph.add_edge(&a, &c);
        assert_eq!(graph.edge_count(), 3);
    }

    #[test]
    fn test_is_empty() {
        let graph: Graph<i32> = Graph::new();
        assert!(graph.is_empty());

        let mut graph2 = Graph::new();
        graph2.add_node(1);
        assert!(!graph2.is_empty());
    }

    #[test]
    fn test_get_neighbors() {
        let mut graph = Graph::new();
        let a = graph.add_node("A");
        let b = graph.add_node("B");
        let c = graph.add_node("C");

        graph.add_edge(&a, &b);
        graph.add_edge(&a, &c);

        let neighbors = get_neighbors(&a);
        assert_eq!(neighbors.len(), 2);

        let neighbors_b = get_neighbors(&b);
        assert_eq!(neighbors_b.len(), 0);
    }

    #[test]
    fn test_out_degree() {
        let mut graph = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        let c = graph.add_node(3);

        assert_eq!(out_degree(&a), 0);

        graph.add_edge(&a, &b);
        assert_eq!(out_degree(&a), 1);

        graph.add_edge(&a, &c);
        assert_eq!(out_degree(&a), 2);

        assert_eq!(out_degree(&b), 0);
    }

    #[test]
    fn test_isolated_nodes() {
        let mut graph = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        let c = graph.add_node(3);

        assert_eq!(graph.isolated_nodes_count(), 3);

        graph.add_edge(&a, &b);
        assert_eq!(graph.isolated_nodes_count(), 2);

        graph.add_edge(&c, &a);
        assert_eq!(graph.isolated_nodes_count(), 1);
    }

    #[test]
    fn test_graph_stats() {
        let mut graph = Graph::new();
        let a = graph.add_node(1);
        let b = graph.add_node(2);
        let c = graph.add_node(3);

        graph.add_edge(&a, &b);
        graph.add_edge(&a, &c);
        graph.add_edge(&b, &c);

        let stats = graph.get_stats();

        assert_eq!(stats.vertices, 3);
        assert_eq!(stats.edges, 3);
        assert_eq!(stats.isolated_nodes, 1);
        assert_eq!(stats.max_out_degree, 2);
        assert_eq!(stats.min_out_degree, 0);
        assert_eq!(stats.avg_out_degree, 1.0);
    }

    #[test]
    fn test_to_dot_basic() {
        let mut graph = Graph::new();
        let a = graph.add_node("A");
        let b = graph.add_node("B");

        graph.add_edge(&a, &b);

        let dot = graph.to_dot("TestGraph");

        assert!(dot.contains("digraph TestGraph"));
        assert!(dot.contains("[label=\"A\"]"));
        assert!(dot.contains("[label=\"B\"]"));
        assert!(dot.contains("0 -> 1"));
    }
}
