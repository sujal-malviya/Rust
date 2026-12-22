pub trait Payment {
    fn process_payment(&self);
}

pub fn pay<T: Payment>(item: &T) {
    item.process_payment();
}