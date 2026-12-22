# LAN Chat

LAN Chat is a Rust command-line project for chatting with people on the same local network, even when that network has no internet access.

![Diagram of computers connected to each other on a peer-to-peer network](./image.png)

The current prototype checks whether two devices can connect over TCP. Text messaging and group chat are still planned.

## Try a connection

Use two computers on the same Wi-Fi or wired LAN, or use two terminals on one computer. Run the commands from the project directory with a stable Rust toolchain that supports the 2024 edition. Cargo may need internet access to download dependencies for the first build. The connection itself runs over the local network.

### Start the listener

```bash
cargo run --example tcp_server
```

The example server listens on port `8000` on all IPv4 interfaces by default. You can pass a different address and port after `--`.

```bash
cargo run --example tcp_server -- 0.0.0.0:9000
```

### Connect from the client

On the other computer or in a second terminal, start the client.

```bash
cargo run start
```

1. Select **1. Connect to friend**.
2. Enter the listener computer's LAN IP and port, such as `192.168.1.10:8000`. If you're using two terminals on the same computer, enter `127.0.0.1:8000`. Use your chosen port if you changed it.
3. The client prints `Connection established!`, closes the test connection, and returns to the menu. The listener logs the client's address.

Select **4. Exit** to close the client. Press **Ctrl+C** in the server terminal to stop the server.
