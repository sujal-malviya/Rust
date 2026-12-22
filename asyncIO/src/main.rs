// tokio::fs::read_to_string("sample.txt").await
// #[tokio::main]
// async fn main() {
//     match tokio::fs::read_to_string("sample.txt").await {
//         Ok(content) => {
//             println!("File Content:");
//             println!("{}", content);
//         }

//         Err(error) => {
//             println!("Error reading file: {}", error);
//         }
//     }
// }


// #[tokio::main]
// async fn main() {
//     match tokio::fs::read_to_string("employee.txt").await {
//         Ok(content) => {
//             println!("File Content:"); 
//             println!("{}",content);
//         },
//         Err(err) => println!("Error: {}",err),
//     }
// }

// using built in function counting word and line .
// #[tokio::main]
// async fn main() {
//     match tokio::fs::read_to_string("employee.txt").await {
//         Ok(content) => {
//             let line_count = content.lines().count();
//             let word_count = content.split_whitespace().count();

//             println!("Lines: {}", line_count);
//             println!("Words: {}", word_count);
//         },
//         Err(err) => println!("Error: {}",err),
//     }
// }


// manual counting word and line inside the paragraph.
// #[tokio::main]
// async fn main() {
//     match tokio::fs::read_to_string("employee.txt").await {
//         Ok(content) => {
//             let mut line_count = 0;
//             let mut word_count = 0;
//             let mut in_word = false;

//             for ch in content.chars() {
//                 match ch {
//                     '\n' => {
//                         line_count += 1;
//                         in_word = false;
//                     }
//                     ' ' | '\t' | '\r' => {
//                         in_word = false;
//                     }
//                     _ => {
//                         if !in_word {
//                             word_count += 1;
//                             in_word = true;
//                         }
//                     }
//                 }
//             }

//             // Account for the last line if the file isn't empty and doesn't end with '\n'
//             if !content.is_empty() && !content.ends_with('\n') {
//                 line_count += 1;
//             }

//             println!("Lines: {}", line_count);
//             println!("Words: {}", word_count);
//         },
//         Err(err) => println!("Error: {}", err),
//     }
// }


#[tokio::main]
async fn main() {
    // let content = "Hi I am Rust !!!";


    // match tokio::fs::write("employeee.txt",content).await {
    //     Ok(()) => println!("File Written successfully"),
    //     Err(error) => println!("Error: {}",error),
    // }

    // let employee_name = "1. Rahul Koni\n2. Lavesh Dhiri\n3. Raju Shrivastav";

    // match tokio::fs::write("employeee.txt",employee_name).await {
    //     Ok(()) => println!("Name are Written"),
    //     Err(error) => println!("Error: {}",error),
    // }

    // match tokio::fs::read_to_string("employeee.txt").await {
    //     Ok(content) => println!("{}",content),
    //     Err(err) => println!("Error: {}",err),
    // }
    // use tokio::fs::OpenOptions;
    // use tokio::io::AsyncWriteExt;

    // let mut file = OpenOptions::new()
    //     .append(true)
    //     .create(true)
    //     .open("employee.txt")
    //     .await
    //     .unwrap();

    // file.write_all(b"\n4. Amit Sharma")
    //     .await
    //     .unwrap();

    // println!("Employee added successfully");
    use tokio::fs::OpenOptions;
    use tokio::io::AsyncWriteExt;
    let content = "1.Ram\n 2.Anuj";

    match tokio::fs::write("employeee.txt",content).await {
        Ok(()) => println!("File data successfull"),
        Err(err) => println!("Error: {}",err),
    }

    match tokio::fs::read_to_string("employeee.txt").await {
        Ok(content) => println!("{}",content),
        Err(err) => println!("Error: {}",err),
    }

    let mut file = OpenOptions::new()
    .append(true)
    .create(true)
    .open("employeee.txt")
    .await
    .unwrap();

    file.write_all(b"\n3.Rahul")
    .await
    .unwrap();

    match tokio::fs::read_to_string("employeee.txt").await {
        Ok(content) => println!("{}",content),
        Err(error) => println!("Error: {}",error),
    }
}

// Write a program that:
// 1. Creates a file named employee.txt and writes three employee names into it.
// 2. Reads the same file asynchronously.
// 3. Prints its contents.
// 4. Handles errors using match.

// exercise
// Modify your program so that:
// 1. It writes three employee names to employee.txt.
// 2. It appends a fourth employee name without overwriting the existing names.
// 3. It reads the file and prints all four names.