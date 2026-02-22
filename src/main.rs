mod front_of_housesss;

pub use crate::front_of_housesss::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}

fn main() {
    println!("Hello, world!");
}
