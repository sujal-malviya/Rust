
use tokio::net::TcpStream;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() {
    let message = "Hello Server";

    match TcpStream::connect("127.0.0.1:8080").await {
        Ok(mut stream) => {
            let length = message.len() as u32;
            let length_bytes = length.to_be_bytes();

            // Send the message length first
            stream.write_all(&length_bytes).await.unwrap();

            // Send the actual message
            stream.write_all(message.as_bytes()).await.unwrap();

            println!("Message sent successfully!");
        }
        Err(error) => println!("Connection failed: {error}"),
    }
}
