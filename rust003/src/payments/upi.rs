use super::traits::Payment;

pub struct Upi {
    pub upi_id:String,
}

impl Payment for Upi {
    fn process_payment (&self) {
        println!("Paid by {} upi_id ",&self.upi_id);
    }
}



