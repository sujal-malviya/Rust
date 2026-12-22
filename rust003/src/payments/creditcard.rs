use super::traits::Payment;

pub struct CreditCard {
    pub card_number : String,
}

impl Payment for CreditCard {
    fn process_payment (&self) {
        println!("Paid by {} card_number ",&self.card_number);
    }
}