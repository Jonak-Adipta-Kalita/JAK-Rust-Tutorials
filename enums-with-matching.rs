#![allow(dead_code)]

#[derive(Debug)]
enum OrderStatus {
    Empty,                                  // no data
    Cart(Vec<Item>),                        // one value (a vector, a growable list: ch. 8)
    Paid(u32, Priority),                    // two values, one is another enum
    Shipped { tracking: String, days: u8 }, // named fields, like a struct
    Cancelled(String),                      // a reason
}

fn main() {}
