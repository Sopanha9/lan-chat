use std::io::{self, BufRead, BufReader, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

pub fn wait_for_friends(port: u16, my_name: &str) -> io::Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    println!(
        "Waiting for a friend on port {}...",
        listener.local_addr()?.port()
    );

    let (stream, _) = listener.accept()?;
    start_chat(stream, my_name)
}

pub fn connect_to_friend(address: &str, my_name: &str) -> io::Result<()> {
    let stream = crate::connect_with_timeout(address)?;
    start_chat(stream, my_name)
}

fn start_chat(mut stream: TcpStream, my_name: &str) -> io::Result<()> {
    let peer = stream.peer_addr()?;
    let incoming = stream.try_clone()?;
    println!("Connected to {peer}. Type a message or /quit to leave.");

    let closed = Arc::new(AtomicBool::new(false));
    let receiver_closed = Arc::clone(&closed);
    let receiver = thread::Builder::new().spawn(move || -> io::Result<()> {
        let result = BufReader::new(incoming)
            .lines()
            .try_for_each(|line| writeln!(io::stdout(), "{}", line?));
        if !receiver_closed.swap(true, Ordering::Relaxed) {
            match &result {
                Ok(()) => writeln!(
                    io::stdout(),
                    "{peer} disconnected. Press Enter to leave the chat."
                )?,
                Err(error) => {
                    eprintln!("Chat with {peer} ended ({error}). Press Enter to leave the chat.")
                }
            }
        }
        result
    })?;

    let send_result = (|| -> io::Result<()> {
        let mut stdin = io::stdin().lock();
        let mut input = String::new();
        while !closed.load(Ordering::Relaxed) {
            input.clear();
            if stdin.read_line(&mut input)? == 0 || closed.load(Ordering::Relaxed) {
                break;
            }

            let message = input.trim_end_matches(['\r', '\n']);
            if message == "/quit" {
                break;
            }
            if !message.is_empty() {
                writeln!(stream, "{my_name}: {message}")?;
            }
        }
        Ok(())
    })();

    // Unblock the receiver on local exit before joining it.
    closed.store(true, Ordering::Relaxed);
    let _ = stream.shutdown(Shutdown::Both);
    let receive_result = receiver
        .join()
        .map_err(|_| io::Error::other("chat receiver thread panicked"))?;
    send_result.and(receive_result)
}
