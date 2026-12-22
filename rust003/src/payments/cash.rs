use crate::payments::upi;

use super::traits::{Payment,pay};
use super::creditcard::CreditCard;
use super::upi::Upi;

struct Cash {
    amount:f64,
}

impl Payment for Cash {
    fn process_payment(&self) {
        println!("{} Cash Paid ",&self.amount);
    }
}

pub fn payment() {
    let cash_payment: Cash = Cash {
        amount :200.00,
    };

    let creditcard_payment = CreditCard {
        card_number:String::from("27029442412"),
    };

    let upi_payment = Upi {
        upi_id:String::from("nadsnd@ktl"),
    };

    // pay(&cash_payment);
    // pay(&creditcard_payment);
    // pay(&upi_payment);

    let cred_pay:&dyn Payment = &creditcard_payment;
    let upi_pay:&dyn Payment = &upi_payment;
    let cash_pay:&dyn Payment = &cash_payment;

    // dynamic_pay_impl(cred_pay);
    // dynamic_pay_impl(cash_pay);
    // dynamic_pay_impl(upi_pay);

    // let pays:Vec<&dyn Payment> = vec![cred_pay,upi_pay,cash_pay];

    // for d in &pays {
    //     d.process_payment();
    // }

    let pays: Vec<Box<dyn Payment>> = vec![
    Box::new(creditcard_payment),
    Box::new(upi_payment),
    Box::new(cash_payment),
    ];

    for payment in &pays {
       payment.process_payment();
    }

}


fn dynamic_pay_impl(item: &dyn Payment) {
    item.process_payment();
}