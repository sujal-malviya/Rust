use std::collections::HashMap;

pub fn hashmap_impl() {
    let mut employee = HashMap::new();

    employee.insert(String::from("Rahul"),50000);
    employee.insert(String::from("Ram"),60000);
    employee.insert(String::from("Ram"),70000);
    // employee.insert(8000,String::from("Halli"));
    employee.insert(String::from("Amit"), 60000);
    employee.insert(String::from("Priya"), 70000);
    let salary = employee.get("Ram");
    let salary1 = employee.get("Priya");
    let salary3 = employee.get("John");

    println!("{:?}",employee);
    println!("Rahul's Salary: {:?}",salary);
    println!("Priya's Salary: {:?}",salary1);
    println!("John's Salary: {:?}",salary3);
    
}


pub fn word_frequency_counter() {
    let text = "apple banana apple orange banana apple";

    let mut counter = HashMap::new();

    for wrd in text.split_whitespace() {
        let val = counter.entry(wrd).or_insert(0);
        *val += 1;
    }

    println!("{:?}",counter);
}


fn std_grade_sys() {
let mut student= HashMap::new();
student.entry("Rahul").or_insert(80);
student.entry("Ram").or_insert(70);
student.entry("Hanu").or_insert(90);

let mut vec:Vec<i32> = vec![];
for (k,v) in &student{
println!("{}: {}",k,v);
vec.push(*v);
}
let mut marks = 0;
for i in 0..vec.len() {
marks = marks + vec[i];
}

println!("Total Marks: {}",marks);
println!("Average Marks: {}",marks/3);

println!("{:?}",student);
}

