use my_derive::HelloMacro;

trait HelloMacro {
    fn hello();
}

#[derive(HelloMacro)]
struct Employee;

fn main() {
    Employee::hello();
}


