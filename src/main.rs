use clap::{Parser, Subcommand};
use std::io::{self, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};
mod chat;
mod discovery;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const CHAT_PORT: u16 = 8000;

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

    discovery::start(my_name.clone(), CHAT_PORT, Arc::clone(&peers));

    loop {
        println!("\n1. Connect to friend");
        println!("2. Create group");
        println!("3. Join group");
        println!("4. Exit");
        println!("5. Wait for a friend");
        let Some(choice) = prompt("\nSelect an option: ")? else {
            break;
        };

        match choice.trim() {
            "1" => {
                if let Some(address) = select_friend(&peers)? {
                    println!("Connecting to {address}...");
                    if let Err(error) = chat::connect_to_friend(&address, &my_name) {
                        eprintln!("Chat with {address} failed: {error}");
                    }
                }
            }
            "2" => println!("Group creation is not implemented yet."),
            "3" => println!("Joining a group is not implemented yet."),
            "4" => break,
            "5" => {
                if let Err(error) = chat::wait_for_friends(CHAT_PORT, &my_name) {
                    eprintln!("Could not complete the incoming chat: {error}");
                }
            }
            _ => {
                println!("Invalid option. Please enter a number from 1 to 5.");
            }
        }
    }

    println!("Exiting Lan-Chat. Goodbye!");
    Ok(())
}

fn select_friend(peers: &discovery::PeerList) -> io::Result<Option<String>> {
    let mut friends: Vec<_> = peers
        .lock()
        .unwrap()
        .iter()
        .map(|(address, name)| (name.clone(), address.clone()))
        .collect();
    friends.sort();

    if friends.is_empty() {
        println!("No friends discovered yet.");
    } else {
        println!("\nAvailable friends:");
        for (index, (name, address)) in friends.iter().enumerate() {
            println!("{}. {name} ({address})", index + 1);
        }
    }

    let Some(input) = prompt("Enter a friend number or host:port (Enter to cancel): ")? else {
        return Ok(None);
    };
    let selection = input.trim();
    if selection.is_empty() {
        return Ok(None);
    }

    if let Ok(number) = selection.parse::<usize>() {
        let friend = number.checked_sub(1).and_then(|index| friends.get(index));
        if friend.is_none() {
            println!("Invalid friend number.");
        }
        return Ok(friend.map(|(_, address)| address.clone()));
    }

    Ok(Some(selection.to_owned()))
}

fn prompt(message: &str) -> io::Result<Option<String>> {
    print!("{message}");
    io::stdout().flush()?;
    let mut input = String::new();
    let bytes_read = io::stdin().read_line(&mut input)?;
    Ok((bytes_read > 0).then_some(input))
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
