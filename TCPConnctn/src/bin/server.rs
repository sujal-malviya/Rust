// use tokio::net::TcpListener;
// use tokio::net::TcpStream;

// #[tokio::main]
// async fn main() {
//     // println!("Hello, world!");
//     let listner = TcpListener::bind("127.0.0.1:8080")
//     .await
//     .expect("Failed to bind address");

//     println!("Listening on 127.0.0.1:8080");

//     loop {
//         match listner.accept().await {
//             Ok((stream,address)) => {
//                 println!("New client connected: {}",address);
//             }
//             Err(error) => {
//                 println!("Connection failed: {}",error);
//             }
//         }
//     }

//     // let client = TcpStream::connect("127.0.0.1:8080")
//     // .await;

//     // println!("Connected to server successfully");

//     // match client.accept().await {
//     //     Ok((stream,address)) => {
//     //         println!("Server connected: {}",address);
//     //     }
//     //     Err(error) => {
//     //         println!("Connection failed: {}",error);
//     //     }
//     // }
// }


// use tokio::net::TcpListener;
// use tokio::io::AsyncReadExt;

// #[tokio::main]
// async fn main() {
//     let listener = TcpListener::bind("127.0.0.1:8080")
//         .await
//         .unwrap();

//     println!("Server is running...");

//     loop {
//         match listener.accept().await {
//             Ok((mut stream, address)) => {
//                 println!("Client connected: {}", address);

//                 tokio::spawn(async move{
//                     let mut buffer = [0u8; 1024];

//                 match stream.read(&mut buffer).await {
//                     Ok(0) => println!("Client Disconnected"),
//                     Ok(n) => {
//                         let message = String::from_utf8_lossy(&buffer[..n]);
//                         println!("Received: {}", message);
//                     }
//                     Err(error) => println!("Read error: {}", error),
//                     }
//                 });
//             }
//             Err(error) => println!("Connection failed: {}", error),
//         }
//     }
// }

// use tokio::io::AsyncWriteExt;
// use std::io::BufReader;
// #[tokio::main]
// async fn main() {
//     let listner = TcpListener::bind("127.0.0.1:8080")
//     .await
//     .unwrap();

//     println!("Server is running...");

//     loop {
//         match listner.accept().await {
//             Ok((mut stream,addr)) => {
//                 println!("Client connected: {}",addr);

//                 tokio::spawn(async move {

//                     let mut buffer = [0u8; 1024];
                    
//                     match stream.read(&mut buffer).await {
//                         Ok(0) => println!("Client Disconnected"),
//                     Ok(n) => {
//                         let message = String::from_utf8_lossy(&buffer[..n]);
//                         println!("Received: {}", message);

//                         stream.write_all(&buffer[..n]).await.unwrap();

//                         println!("Message sent successfully!");
//                     }
//                     Err(error) => println!("Read error: {}", error),
//                     }
//                 });
//             }
//             Err(err) => {
//                 println!("Connection failed: {}",err);
//         }
//     }
// }
// // let mut reader = BufReader::new(stream);
// // let mut message = String::new();

// // loop {
// //     message.clear();

// //     match reader.read_line(&mut message).await {
// //         Ok(0) => break,
// //         Ok(_) => println!("Received: {}", message.trim_end()),
// //         Err(error) => {
// //             println!("Error: {error}");
// //             break;
// //         }
// //     }
// // }
// }

use tokio::net::TcpListener;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();

    println!("Server running...");

    loop {
        match listener.accept().await {
            Ok((stream, address)) => {
                println!("Client connected: {}", address);

                tokio::spawn(async move {
                    let mut reader = BufReader::new(stream);
                    let mut message = String::new();

                    loop {
                        message.clear();

                        match reader.read_line(&mut message).await {
                            Ok(0) => {
                                println!("Client disconnected");
                                break;
                            }
                            Ok(_) => {
                                println!("Received: {}", message.trim_end());

                                if let Err(error) = reader
                                    .get_mut()
                                    .write_all(message.as_bytes())
                                    .await
                                {
                                    println!("Write error: {}", error);
                                    break;
                                }
                            }
                            Err(error) => {
                                println!("Read error: {}", error);
                                break;
                            }
                        }
                    }
                });
            }
            Err(error) => println!("Connection error: {}", error),
        }
    }
}