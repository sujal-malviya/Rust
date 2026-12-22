// Practice Exercise 5
// Create two unit-like structs:
// struct Admin;
// struct Customer;

// Your tasks:
// 1. Create one instance of each.
// 2. Write a function called check_role.
// 3. Pass both instances to that function.
// 4. Print a message confirming that both roles exist.
// Hint: Your function can accept:
// fn check_role(admin: &Admin, customer: &Customer)

struct Admin;

struct Customer;

pub fn unit_struct_impl() {
    let admin = Admin;

    let customer = Customer;

    check_role(&customer, &admin);
}

fn check_role(customer: &Customer, admin: &Admin) {
    println!("Both of them exists");
}
