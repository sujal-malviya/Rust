pub trait Details {
    fn display_details(&self);
}

pub fn print_details<T: Details>(item: &T) {
    item.display_details();
}