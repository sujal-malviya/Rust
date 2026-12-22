use std::env;

fn main() {
    // let args: Vec<String> = env::args().collect();

    // let query = args.get(1);
    // let filename = args.get(2);

    // println!("{:?}", query);
    // println!("{:?}", filename);

    // match query {
    //     Some(value)=> println!("Search word: {}",value),
    //     None => println!("Missing search word"),
    // }

    // let filename = args.get(2);

    // match filename {
    // Some(value) => println!("Filename: {}", value),
    // None => println!("Missing filename"),
    // }

    // let content = std::fs::read_to_string("sample.txt");

    // match content {
    //     Ok(value) => println!("{:?}",value),
    //     other_none => println!("No data inside"),
    // }

    let data:Vec<String> = env::args().collect();
    // println!(data.get(2));

    let filename = match data.get(2) {
        Some(value) => value,
        None => {
            println!("Missing filename");
            return;
        }
    };
    
    let content = std::fs::read_to_string(filename);

    match content {
        Ok(value) => println!("{:?}",value),
        Err(error) =>println!("Error reading file: {}",error),
    }

    

}


fn search(query: &str, contents: &str) -> Vec<String> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line.to_string());
        }
    }

    results
}