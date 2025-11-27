# Graph Library - Rust Implementation

A production-ready graph library implementing common graph algorithms with memory-safe architecture using Rust's smart pointers.

## Features

- **Memory Safe**: Uses `Rc<RefCell<>>` and `Weak<>` to prevent memory leaks
- **BFS (Breadth-First Search)**: Level-order traversal
- **DFS (Depth-First Search)**: Deep exploration
- **Shortest Path**: Find minimum-edge paths
- **Cycle Detection**: Detect cycles using DFS with coloring
- **Utilities**: Statistics, DOT export for GraphViz visualization

## Architecture

The library uses smart pointers for safe memory management:

```
Graph owns nodes:     Rc<RefCell<Node<T>>>  (strong references)
Edges between nodes:  Weak<RefCell<Node<T>>> (weak references)
```

This architecture guarantees **no memory leaks** even when cycles exist in the graph!

## 🚀 Quick Start

### Add to your `Cargo.toml`

```toml
[dependencies]
colored = "3.0.0"  # Optional: for colored output
```

### Basic Usage

```rust
use graph_lib::{Graph, algorithms::{bfs, dfs, shortest_path}};

// Create a graph
let mut graph = Graph::new();

// Add nodes
let a = graph.add_node("A");
let b = graph.add_node("B");
let c = graph.add_node("C");
let d = graph.add_node("D");

// Add edges: A → B → C
//            A → D → C
graph.add_edge(&a, &b);
graph.add_edge(&b, &c);
graph.add_edge(&a, &d);
graph.add_edge(&d, &c);

// BFS traversal from A
let bfs_result = bfs(&a);
println!("BFS: {:?}", bfs_result);
// Output: ["A", "B", "D", "C"]

// DFS traversal from A
let dfs_result = dfs(&a);
println!("DFS: {:?}", dfs_result);
// Output: ["A", "D", "C", "B"] (or similar, depends on edge order)

// Find shortest path A → C
let path = shortest_path(&a, &c);
println!("Shortest path: {:?}", path);
// Output: Some(["A", "B", "C"]) or Some(["A", "D", "C"])

// Check for cycles
println!("Has cycle: {}", graph.has_cycle());
// Output: false
```

## Examples

### 1. Social Network Analysis

```rust
use graph_lib::{Graph, algorithms::{bfs, shortest_path}};

let mut network = Graph::new();

// People
let alice = network.add_node("Alice");
let bob = network.add_node("Bob");
let charlie = network.add_node("Charlie");
let diana = network.add_node("Diana");

// Friendships
network.add_edge(&alice, &bob);
network.add_edge(&bob, &charlie);
network.add_edge(&charlie, &diana);

// Find degrees of separation
if let Some(path) = shortest_path(&alice, &diana) {
    println!("Alice knows Diana through: {:?}", path);
    println!("Degrees of separation: {}", path.len() - 1);
}
```

### 2. Maze Solver

```rust
use graph_lib::{Graph, algorithms::shortest_path};

let mut maze = Graph::new();

// Create maze cells
let start = maze.add_node("START");
let cell1 = maze.add_node("Cell1");
let cell2 = maze.add_node("Cell2");
let exit = maze.add_node("EXIT");

// Connect passages
maze.add_edge(&start, &cell1);
maze.add_edge(&cell1, &cell2);
maze.add_edge(&cell2, &exit);

// Find path
if let Some(path) = shortest_path(&start, &exit) {
    println!("Solution: {:?}", path);
}
```

### 3. Cycle Detection

```rust
use graph_lib::Graph;

let mut graph = Graph::new();
let a = graph.add_node(1);
let b = graph.add_node(2);
let c = graph.add_node(3);

// Create cycle: A → B → C → A
graph.add_edge(&a, &b);
graph.add_edge(&b, &c);
graph.add_edge(&c, &a);

assert!(graph.has_cycle());
```

## Running Tests

```bash
# All tests (unit + integration)
cargo test

# Specific test file
cargo test --test bfs_tests
cargo test --test dfs_tests
cargo test --test path_tests
cargo test --test cycle_tests
cargo test --test graph_tests

# With output
cargo test -- --nocapture
```

## Running Examples

```bash
# Basic usage
cargo run --example basic_usage

# Maze solver
cargo run --example maze_solver

# Social network analysis
cargo run --example social_network
```

## API Documentation

Generate and view the documentation:

```bash
cargo doc --open
```

## Utilities

### Graph Statistics

```rust
use graph_lib::Graph;

let mut graph = Graph::new();
// ... add nodes and edges ...

let stats = graph.get_stats();
println!("Vertices: {}", stats.vertices);
println!("Edges: {}", stats.edges);
println!("Max out-degree: {}", stats.max_out_degree);
```

### GraphViz Export

```rust
use graph_lib::Graph;

let mut graph = Graph::new();
// ... build graph ...

// Export to DOT format
let dot = graph.to_dot("MyGraph");

// Save to file
graph.save_dot("graph.dot", "MyGraph").unwrap();

// Visualize with: dot -Tpng graph.dot -o graph.png
```

## Algorithm Complexity

| Algorithm       | Time Complexity | Space Complexity |
| --------------- | --------------- | ---------------- |
| BFS             | O(V + E)        | O(V)             |
| DFS             | O(V + E)        | O(V)             |
| Shortest Path   | O(V + E)        | O(V)             |
| Cycle Detection | O(V + E)        | O(V)             |

Where:

- V = number of vertices
- E = number of edges

## Key Design Decisions

### Why `Rc` and `Weak`?

```rust
// Graph owns all nodes via strong Rc references
pub struct Graph<T> {
    nodes: Vec<Rc<RefCell<Node<T>>>>,
}

// Edges use Weak to prevent cycles
pub struct Node<T> {
    value: T,
    edges: Vec<Weak<RefCell<Node<T>>>>,  // Weak!
}
```

**Benefits:**

- No memory leaks (even with cycles in graph)
- Shared ownership where needed
- Interior mutability via `RefCell`
- Clean `Drop` behavior
