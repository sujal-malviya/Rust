
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt,AsyncWriteExt};

#[tokio::main]
async fn main() {
    let message = "Hello Server";

    match TcpStream::connect("127.0.0.1:8080").await {
        Ok(mut stream) => {
            println!("Connected to server successfully!");

            // stream.write_all(message.as_bytes()).await.unwrap();
            stream.write_all(b"Hello\n").await.unwrap();
            stream.write_all(b"World\n").await.unwrap();

            println!("Message sent successfully!");


            let mut buffer = [0u8; 1024];
            
            match stream.read(&mut buffer).await {
                Ok(n) => {
                    let response = String::from_utf8_lossy(&buffer[..n]);
                    println!("Server reponse : {}",response);
                }
                Err(error) => {
                    println!("Read Error: {}",error);
                }
            }
        }
        Err(error) => {
            println!("Connection failed: {}", error);
        }
    }
}
