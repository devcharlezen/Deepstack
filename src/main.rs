use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7000").unwrap();
    println!("Listening on {:?}", listener.local_addr().unwrap());

    loop {
        match listener.accept() {
            Ok((stream, address)) => {
                println!("Connection established from {:?}", address);
                // Handle the connection (stream) here
            }
            Err(e) => {
                println!("Error accepting connection: {:?}", e);
            }
        }
    }
}
