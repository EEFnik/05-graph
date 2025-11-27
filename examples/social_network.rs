//! Example of social network
//!

use colored::*;
use graph_lib::{
    algorithms::{bfs, dfs, shortest_path},
    Graph,
};

fn main() {
    println!("{}", "=== SOCIAL NETWORK ANALYSIS ===".bold().cyan());
    println!();

    let mut network = Graph::new();

    let alice = network.add_node("Alice");
    let bob = network.add_node("Bob");
    let charlie = network.add_node("Charlie");
    let diana = network.add_node("Diana");
    let eve = network.add_node("Eve");
    let frank = network.add_node("Frank");
    let grace = network.add_node("Grace");

    network.add_edge(&alice, &bob);
    network.add_edge(&alice, &charlie);

    network.add_edge(&bob, &charlie);
    network.add_edge(&bob, &diana);

    network.add_edge(&charlie, &diana);
    network.add_edge(&charlie, &eve);

    network.add_edge(&diana, &eve);
    network.add_edge(&diana, &frank);

    network.add_edge(&eve, &grace);

    network.add_edge(&frank, &grace);

    println!();

    println!("{}", "Network connections:".yellow().bold());
    println!("  Alice → Bob, Charlie");
    println!("  Bob → Charlie, Diana");
    println!("  Charlie → Diana, Eve");
    println!("  Diana → Eve, Frank");
    println!("  Eve → Grace");
    println!("  Frank → Grace");
    println!();

    println!("{}", "1. BFS: People Alice can reach:".green().bold());
    let alice_network = bfs(&alice);
    println!("  {:?}", alice_network);
    println!(
        "      Alice is connected to {} people (including herself)",
        alice_network.len()
    );
    println!();

    println!(
        "{}",
        "2. DFS: Deep Bob exploratation from Bob".blue().bold()
    );
    let bob_exploratation = dfs(&bob);
    println!("  {:?}", bob_exploratation);
    println!();

    println!(
        "{}",
        "3. Shortest Path: Degrees of separation".purple().bold()
    );
    match shortest_path(&alice, &grace) {
        Some(path) => {
            println!(
                "  {} -> {}: {} degrees",
                "Alice".cyan(),
                "Grace".cyan(),
                path.len() - 1
            );
            println!(
                "      Path: {}",
                path.iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(" -> ")
            );
        }
        None => println!("  Alice -> Grace: No connections"),
    }
    println!();

    match shortest_path(&bob, &frank) {
        Some(path) => {
            println!(
                "  {} -> {}: {} degrees",
                "Bob".cyan(),
                "Frank".cyan(),
                path.len() - 1
            );
            println!(
                "      Path: {}",
                path.iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(" -> ")
            );
        }
        None => println!("  Bob -> Frank: No connections"),
    }
    println!();

    match shortest_path(&charlie, &grace) {
        Some(path) => {
            println!(
                "  {} -> {}: {} degrees",
                "Charlie".cyan(),
                "Grace".cyan(),
                path.len() - 1
            );
            println!(
                "      Path: {}",
                path.iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(" -> ")
            );
        }
        None => println!("  Charlie -> Grace: No connections"),
    }
    println!();

    println!("{}", "4. Checking reverse connections:".yellow().bold());
    match shortest_path(&grace, &alice) {
        Some(path) => {
            println!("  Grace -> Alice: {} steps", path.len() - 1);
        }
        None => {
            println!(
                "  Grace -> Alice: {} (One-way friendships)",
                "No Path".red()
            );
        }
    }
    println!();

    println!("{}", "5. Network Analysis".cyan().bold());
    let alice_reach = bfs(&alice);
    println!(
        "  Alice's network size: {} people",
        alice_reach.len().to_string().cyan()
    );

    let bob_reach = bfs(&bob);
    println!(
        "  Bob's network size: {} people",
        bob_reach.len().to_string().cyan()
    );

    let charlie_reach = bfs(&charlie);
    println!(
        "  Charlie's network size: {} people",
        charlie_reach.len().to_string().cyan()
    );

    let diane_reach = bfs(&diana);
    println!(
        "  Diana's network size: {} people",
        diane_reach.len().to_string().cyan()
    );

    let eve_reach = bfs(&eve);
    println!(
        "  Eve's network size: {} people",
        eve_reach.len().to_string().cyan()
    );

    let frank_reach = bfs(&frank);
    println!(
        "  Frank's network size: {} people",
        frank_reach.len().to_string().cyan()
    );

    let grace_reach = bfs(&grace);
    println!(
        "  Grace's network size: {} people",
        grace_reach.len().to_string().cyan()
    );
    if grace_reach.len() == 1 {
        println!("  {} Grace doesn't know anyone!", "!!!".yellow());
    }
    println!();

    println!(
        "{}",
        "6. 'Six Degrees of Separation' Test:".magenta().bold()
    );
    let pairs = [
        (&alice, &grace, "Alice", "Grace"),
        (&bob, &frank, "Bob", "Frank"),
        (&charlie, &grace, "Charlie", "Grace"),
    ];

    for (from, to, from_name, to_name) in pairs.iter() {
        if let Some(path) = shortest_path(from, to) {
            let degree = path.len() - 1;
            let status = if degree <= 6 { "Y".green() } else { "N".red() };

            println!(
                "   {} {} -> {}: {} degrees {}",
                status,
                from_name,
                to_name,
                degree,
                if degree <= 6 {
                    "within 6!".green()
                } else {
                    "too far".red()
                }
            );
        } else {
            println!(" x {} -> {}: No connection", from_name, to_name);
        }
    }

    println!();
    println!("{}", "=== ANALYSIS COMPLETE ===".bold().cyan());
}
