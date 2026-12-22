use super::traits::Details;
pub struct Employee {
    pub name:String,
    pub salary:f64,
}

impl Details for Employee {
    fn display_details(&self) {
        println!("Name: {}",self.name);
        println!("Salary: {}",self.salary);
    }
}

