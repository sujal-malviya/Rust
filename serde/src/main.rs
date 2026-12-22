use core::error;

use serde::{Deserialize, Serialize, de::value};

// #[derive(Serialize,Deserialize,Debug)]
// struct Employee {
//     #[serde(rename = "employee_name")]
//     name:String,
//     // age:u32,
//     // #[serde(default)]
//     // salary:f64,
//     status:EmployeeStatus,
//     employeeId : EmployeeId,

    // #[serde(default = Some("default_department"))]
    // #[serde(flatten)]
    // department:Department,
// }

// #[derive(Serialize,Deserialize,Debug)]
// struct Department {
//     department_name:String,
//     department_id:u32,
// }

// fn default_department() -> String  {
//     String::from("General")
// }

// #[derive(Serialize,Deserialize,Debug)]
// enum EmployeeStatus {
//     Active,
//     Inactive,
//     OnLeave,
// }

// #[derive(Serialize, Deserialize, Debug)]
// #[serde(tag="type",content="data")]
// enum EmployeeStatus {
//     Active(u32),
//     Inactive,
//     OnLeave(String),
// }

// #[derive(Serialize,Deserialize,Debug)]
// #[serde(untagged)]
// enum EmployeeId {
//     Number(u32),
//     Text(String),
// }

#[derive(Serialize,Deserialize,Debug)]
struct Employee {
    id: u32,
    name:String,
    age:u32,
    salary:f64,
}
fn main() {
    // println!("Hello, world!");
    // let employee = Employee {
    //     name:String::from("rahul"),
    //     age:22,
    //     salary:20000.00
    // };

    // //Serialization
    // let json_data = serde_json::to_string_pretty(&employee).unwrap();


    // println!("JSon: {}",json_data);

    // //Deserialization
    // let emp_data:Employee = serde_json::from_str(&json_data).unwrap();

    // println!("Employee Data: {:?}",emp_data); 

    // let json_string = r#"{
    // "employee_name": "Rahul",
    // "age": 22,
    // "salary": 20000.0,
    // "department":null
    // }"#;

//     let empl_data:Employee = serde_json::from_str(&json_string).unwrap();
    
//     println!("Data: {:?}",empl_data);


    // let employee = Employee {
    //     name:String::from("Sujal"),
    //     age:22,
    //     salary:20000.00,
    //     department:  {
    //         department_name:String::from("ISE"),
    //         department_id:2,
    //     }
    // }

    // let employee_json = r#"{
    // "employee_name": "Rahul",
    // "age": 22,
    // "department_name": "IT",
    // "department_id": 101
    
    // }"#;

    // let emp_data:Employee = serde_json::from_str(&employee_json).unwrap();
    // println!("{:?}",emp_data);


    //serde with enums : 

    // let json_employee = r#"{
    // "employee_name":"Rahul",
    // "age":22,
    // "status":"Active"
    // }"#;

    // let employee_data:Employee = 
    // serde_json::from_str(&json_employee).unwrap();

    // println!("{:?}",employee_data);


    // let json_emp = r#"{
    // "employee_name":"Rahul",
    // "status":{
    // "Active":101
    // }
    // }"#;

    // let emp_data:Employee = 
    // serde_json::from_str(&json_emp).unwrap();

    // println!("{:?}",emp_data);

    // let emp_json_data = r#"{
    // "employee_name": "Rahul",
    // "status": {
    //     "type": "OnLeave",
    //     "data": "Fever"},
    // "employeeId": "EMP101"
    // }"#;

    // let emp_deserialize_data :Employee = 
    // serde_json::from_str(&emp_json_data).unwrap();

    // println!("{:?}",emp_deserialize_data);

    // serde json file handling - creatign a json file with the help of serde json : employee.json
    // let employee = Employee {
    //     name:String::from("Rahul"),
    //     age:22,
    //     salary:20000.0,
    // };

    // let emp_to_json = serde_json::to_string_pretty(&employee).unwrap();

    // std::fs::write("employee.json",emp_to_json).unwrap();

    // println!("Employee data saved successfully!");

    // let emp = Employee {
    //     name:String::from("Ram"),
    //     age:22,
    //     salary:30000.0,
    // };

    // let emp_serialize =  serde_json::to_string_pretty(&emp).unwrap();

    // std::fs::write("emp.json",emp_serialize).unwrap();

    // // println!("File got Added.");

    // let json_data = std::fs::read_to_string("emp.json").unwrap();
    // let employee:Employee = serde_json::from_str(&json_data).unwrap();

    // println!("{:?}",employee);


    // let result = read_employee();

    // match result {

    //     Ok(value) => {
    //         println!("{:?}",value);
    //     }
    //     Err(err) => {
    //         println!("Error: {}",err);
    //     }
        
    // }


    // let employee = Employee {
    //     name:String::from("Sujal"),
    //     age:22,
    //     salary:20000.0,
    // };
    // let employee1 = Employee {
    //     name:String::from("Ram"),
    //     age:22,
    //     salary:30000.0,
    // };

    // let employee2 = Employee {
    //     name:String::from("Gujju"),
    //     age:22,
    //     salary:40000.0,
    // };

    // let employees:Vec<Employee> = vec![employee,employee1,employee2];



    // let result = write_employee(&employee);

    // match result {
    //     Ok(val) => {
    //         println!("{:?}",val);
    //     }
    //     Err(err) =>{
    //         println!("Error: {}",err);
    //     }
    // }

    // let result = read_write_employee(&employee);

    // match result {
    //     Ok(val) => {
    //         println!("{:?}",val);
    //     }
    //     Err(error) => {
    //         println!("{}",error);
    //     }
    // }

    // let result = read_write_employees(employees);

    // match result {

    //     Ok(employee_data) => {
    //         println!("Employees retrieved successfully:");

    //         for employee in employee_data {
    //             println!("{:?}",employee);
    //         }
    //     }
    //     Err(error) => {
    //         println!("Error: {}",error);
    //     }
    // }

    let employee = Employee {
        id:01,
        name:String::from("Sujal"),
        age:22,
        salary:20000.0,
    };

    // let result = update_employee_salary(1,30000.0);

    // println!("{:?}",result);
    match delete_employee(1) {
    Ok(()) => println!("id updated successfully"),
    Err(e) => println!("Error: {}", e),
    }
    
    //   write_employee(&employee);  
            
    
}

fn read_employee() -> Result<Employee, Box<dyn std::error::Error>> {
    let json_emp_data = std::fs::read_to_string("emp.json")?;

    let emp:Employee = serde_json::from_str(&json_emp_data)?;

    Ok(emp)
}


fn write_employee(emp: &Employee) -> Result<(), Box<dyn std::error::Error>> {

    let json_emp = serde_json::to_string_pretty(&emp)?;
      std::fs::write("emp.json",json_emp)?;

    Ok(())
}

fn read_write_employee(emp: &Employee) -> Result<Employee, Box<dyn std::error::Error>> {
    
    let json_data = serde_json::to_string_pretty(&emp)?;

    std::fs::write("emp.json",json_data)?;

    let emp_data:String =  std::fs::read_to_string("emp.json")?;

    let employee_data:Employee = serde_json::from_str(&emp_data)?;



    Ok(employee_data)
}

fn read_write_employees(employees: Vec<Employee>) -> Result<Vec<Employee>, Box<dyn std::error::Error>> {

    let mut vec:Vec<Employee> = vec![];
        let json_data =  serde_json::to_string_pretty(&employees)?;

        std::fs::write("emp.json", json_data)?;

        let emp_data_str = std::fs::read_to_string("emp.json")?;

        let employee_data = serde_json::from_str(&emp_data_str)?;
           
    Ok(employee_data)
}

fn update_employee_salary(id:u32,new_salary:f64) -> Result<(), Box<dyn std::error::Error>> {
    let json_data = std::fs::read_to_string("emp.json")?;

    let mut emp_data:Vec<Employee> = serde_json::from_str(&json_data)?;


    let mut found = false;

    for empd in &mut emp_data {
        if empd.id == id {
            empd.salary = new_salary;
            found = true;
            break;
        }
    }

    if !found {
        return Err("Employee ID not found".into());
    }

    let updated_json = serde_json::to_string_pretty(&emp_data)?;

    std::fs::write("emp.json", updated_json)?;

    Ok(())
}


fn delete_employee(
    id: u32
) -> Result<(), Box<dyn std::error::Error>> {

    let read_emp = std::fs::read_to_string("emp.json")?;

    let mut employee: Vec<Employee> =
        serde_json::from_str(&read_emp)?;

    let original_len = employee.len();

    employee.retain(|empd| empd.id != id);

    if employee.len() == original_len {
        return Err("Employee ID not found".into());
    }

    let updated_json = serde_json::to_string_pretty(&employee)?;

    std::fs::write("emp.json", updated_json)?;

    Ok(())
}