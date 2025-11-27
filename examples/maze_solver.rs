//! Maze solver with BFS
//!
//! Showing using BFS for finding shortest path in maze

use colored::*;
use graph_lib::{algorithms::shortest_path, Graph};

fn main() {
    println!("{}", "=== MAZE SOLVER ===".bold().cyan());
    println!();

    println!("Creating maze as a graph");
    let mut maze = Graph::new();

    let start = maze.add_node("START");
    let exit = maze.add_node("EXIT");
    let cell1 = maze.add_node("Cell-1");
    let cell2 = maze.add_node("Cell-2");
    let cell3 = maze.add_node("Cell-3");
    let cell4 = maze.add_node("Cell-4");
    let cell5 = maze.add_node("Cell-5");
    let cell6 = maze.add_node("Cell-6");
    let cell7 = maze.add_node("Cell-7");

    maze.add_edge(&start, &cell1);
    maze.add_edge(&cell1, &cell2);

    maze.add_edge(&start, &cell3);
    maze.add_edge(&cell1, &cell4);
    maze.add_edge(&cell2, &exit);

    maze.add_edge(&cell3, &cell4);
    maze.add_edge(&cell4, &exit);

    maze.add_edge(&cell3, &cell6);
    maze.add_edge(&exit, &cell7);
    maze.add_edge(&cell7, &cell5);
    maze.add_edge(&cell5, &cell6);

    println!("{} nodes in the maze", maze.node_count());
    println!();

    println!("{}", "Maze layout:".yellow().bold());
    println!("  {} ─→ {} ─→ {}", "S".green(), 1, 2);
    println!("  │     │     │");
    println!("  ↓     ↓     ↓");
    println!("  3 ─→  4 ─→  {}", "E".red());
    println!("  │           │");
    println!("  ↓           ↓");
    println!("  6 ←─  5 ←─  7");
    println!();

    println!("{}", "finding shortest path from START to EXIT...".cyan());

    match shortest_path(&start, &exit) {
        Some(path) => {
            println!(
                "{} {}",
                "Path found!".green().bold(),
                format_args!("(length: {})", path.len())
            );
            print!("{}", "Path: ".yellow());
            for (i, cell) in path.iter().enumerate() {
                if i == 0 {
                    print!("{}", cell.to_string().green().bold());
                } else if i == path.len() - 1 {
                    print!(" -> {}", cell.to_string().red().bold());
                } else {
                    print!(" -> {}", cell);
                }
            }
            println!();

            println!("{}", "Path analysis:".cyan());
            println!("  - Total steps: {}", path.len() - 1);
            println!("  - Cells visited: {:?}", path);
        }
        None => {
            println!("{}", "x No path found!".red().bold());
        }
    }
    println!();

    println!("{}", "Testing other paths:".yellow());

    if let Some(path) = shortest_path(&start, &cell6) {
        println!(
            "  START -> Cell-6: {} steps ({:?})",
            path.len() - 1,
            path.iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .join(" -> ")
        );
    }

    if let Some(path) = shortest_path(&cell2, &cell6) {
        println!(
            "  Cell-2 -> Cell-6: {} steps ({:?})",
            path.len() - 1,
            path.iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .join(" -> ")
        );
    }

    match shortest_path(&exit, &start) {
        Some(path) => println!(" EXIT -> START: {} steps", path.len() - 1),
        None => println!("  EXIT -> START: {}", "No path (one-way maze)".red()),
    }

    println!();
    println!("{}", "=== MAZE SOLVED".bold().cyan());
}
