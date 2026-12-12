use crate::validation::validate;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread::spawn;
use std::time::Duration;

fn handle_client(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    loop {
        let bytes_read = reader.read_line(&mut line)?;
        if bytes_read == 0 {
            break;
        }
        if line.trim() == "exit" || line.trim() == "quit" {
            break;
        } else {
            let response = match validate(&line) {
                Ok(socket) => format!("Ok: {} {}\n", socket.ip(), socket.port()),
                Err(err) => format!("Err: {}\n", err),
            };
            stream.write_all(response.as_bytes())?;
        }
        line.clear();
    }
    Ok(())
}

pub fn run_server(bind_addr: SocketAddr) -> io::Result<()> {
    let listener = TcpListener::bind(bind_addr)?;
    println!("epvalid started on {}", bind_addr);
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let _handle = spawn(move || {
                    if let Err(err) = handle_client(stream) {
                        eprintln!("{}", err);
                    }
                });
            }
            Err(err) => eprintln!("{}", err),
        }
    }
    Ok(())
}
