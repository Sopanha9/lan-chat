use clap::{Parser, Subcommand};
use std::io::{self, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};
mod discovery;
mod chat;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Parser)]
#[command(version, about = "A simple LAN chat application")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the interactive LAN-Chat menu
    Start,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Start => run_menu(),
    }
}

fn run_menu() -> io::Result<()> {

    const BANNER: &str = include_str!("banner3.txt");
    println!("{BANNER}");
    println!("Lan-Chat v{}", env!("CARGO_PKG_VERSION"));
    println!("Lan-Chat is a simple LAN chat application written in Rust.");

    let peers: discovery::PeerList = Arc::new(Mutex::new(HashMap::new()));

    let Some(name_input) = prompt("Enter your display name: ")? else {
        return Ok(());
    };
    let my_name = name_input.trim().to_string();

    discovery::start(my_name ,8000, Arc::clone(&peers));


    loop {
        println!("\n1. Connect to friend");
        println!("2. Create group");
        println!("3. Join group");
        println!("4. Exit");
        let Some(choice) = prompt("\nSelect an option: ")? else {
            break;
        };

        match choice.trim() {
            "1" => {
                let list = peers.lock().unwrap();
                if list.is_empty() {
                    println!("No friends found yet. Wait 2 seconds and try again.")
                }else {
                    print!("\nAvailable Friends:");
                    for (addr, name) in list.iter() {
                        print!("- {name} ({addr})");
                    }
                }


            }
            "2" => println!("Group creation is not implemented yet."),
            "3" => println!("Joining a group is not implemented yet."),
            "4" => break,
            _ => {
                println!("Invalid option. Please enter 1, 2, 3, or 4.");
            }
        }
    }

    println!("Exiting Lan-Chat. Goodbye!");
    Ok(())
}

fn prompt(message: &str) -> io::Result<Option<String>> {
    print!("{message}");
    io::stdout().flush()?;


    let mut input = String::new();
    let bytes_read = io::stdin().read_line(&mut input)?;
    Ok((bytes_read > 0).then_some(input))
}

fn connect_to_friend(address: &str) {
    println!(
        "Connecting to {address} (TCP timeout: {} seconds)...",
        CONNECT_TIMEOUT.as_secs()
    );

    match connect_with_timeout(address) {
        Ok(_stream) => println!("Connection established!"),
        Err(error) => {
            eprintln!("Connection failed: {error}");
            eprintln!(
                "Check the receiver's IP and port and make sure the TCP listener is running."
            );
        }
    }
}

fn connect_with_timeout(address: &str) -> io::Result<TcpStream> {
    let addresses = address.to_socket_addrs()?;
    let deadline = Instant::now() + CONNECT_TIMEOUT;
    let mut last_error = io::Error::new(
        io::ErrorKind::AddrNotAvailable,
        "address did not resolve to any endpoints",
    );

    for address in addresses {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "connection timed out",
            ));
        }

        match TcpStream::connect_timeout(&address, remaining) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = error,
        }
    }

    Err(last_error)
}
