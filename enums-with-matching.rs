// Rust Book ch. 6: enums, match, if let, let...else
// Run with:  rustc --edition 2021 enums_matching.rs && ./enums_matching

#[derive(Debug)]
struct Item {
    name: String,
    price: u32,
}

#[derive(Debug)]
enum Priority {
    Normal,
    Express,
}

#[derive(Debug)]
enum OrderStatus {
    Empty,
    Cart(Vec<Item>),
    Paid(u32, Priority),
    Shipped { tracking: String, days: u8 },
    Cancelled(String),
}

impl OrderStatus {
    // ---------- match: every variant must be handled ----------
    // Matching on &self means the bindings are references: nothing is moved.
    fn describe(&self) -> String {
        match self {
            OrderStatus::Empty => String::from("Nothing here yet"),
            OrderStatus::Cart(items) => format!("Cart with {} item(s)", items.len()),
            OrderStatus::Paid(amount, priority) => {
                // Braces let an arm run several lines.
                // A match can sit inside another match.
                let speed = match priority {
                    Priority::Normal => "normal",
                    Priority::Express => "express",
                };
                format!("Paid {} ({} delivery)", amount, speed)
            }
            OrderStatus::Shipped { tracking, days } => {
                format!("Shipped: {}, arrives in {} day(s)", tracking, days)
            }
            OrderStatus::Cancelled(reason) => format!("Cancelled: {}", reason),
        }
    }

    // ---------- A match that changes state ----------
    fn pay(&mut self, priority: Priority) {
        match self {
            OrderStatus::Cart(items) => {
                let mut total = 0;
                for item in items {
                    println!("  - {}: {}", item.name, item.price);
                    total += item.price;
                }

                // Matching an Option<u32>
                let final_price = match find_discount(total) {
                    Some(discount) => total - discount,
                    None => total,
                };

                *self = OrderStatus::Paid(final_price, priority);
            }
            // `other` catches all remaining variants AND gives us the value
            other => println!("Can't pay. {}", other.describe()),
        }
    }

    // ---------- `_` catches the rest and ignores it ----------
    fn can_cancel(&self) -> bool {
        match self {
            OrderStatus::Cart(_) => true, // _ ignores the data
            OrderStatus::Paid(_, _) => true,
            _ => false,
        }
    }

    // ---------- let...else: get the value, or leave early ----------
    fn tracking_message(&self) -> String {
        let OrderStatus::Shipped { tracking, .. } = self else {
            // `..` above ignores the other fields.
            // This block MUST leave the function (or loop).
            return String::from("No tracking number yet");
        };

        // `tracking` is usable here, with no extra indentation
        format!("Track your parcel with {}", tracking)
    }
}

fn find_discount(total: u32) -> Option<u32> {
    if total > 1000 {
        Some(100)
    } else {
        None
    }
}

// Matching on plain numbers, with a catch-all
fn delivery_days(code: u8) -> u8 {
    match code {
        1 => 2,
        2 => 5,
        _ => 10,
    }
}

fn main() {
    let mut order = OrderStatus::Empty;
    println!("{}", order.describe());

    order.pay(Priority::Normal); // fails: there is no cart

    order = OrderStatus::Cart(vec![
        Item {
            name: String::from("Rust Book"),
            price: 900,
        },
        Item {
            name: String::from("Ferris Mug"),
            price: 300,
        },
    ]);
    println!("{}", order.describe());
    println!("Can cancel? {}", order.can_cancel());

    order.pay(Priority::Express);
    println!("{}", order.describe());

    // ---------- if let: care about only one pattern ----------
    if let OrderStatus::Paid(amount, _) = &order {
        println!("Receipt: {}", amount);
    }

    println!("{}", order.tracking_message());

    order = OrderStatus::Shipped {
        tracking: String::from("IN12345"),
        days: delivery_days(1),
    };
    println!("{}", order.describe());
    println!("{}", order.tracking_message());

    // ---------- if let ... else ----------
    if let OrderStatus::Empty = order {
        println!("Start shopping!");
    } else {
        println!("Order is in progress");
    }

    let history = vec![
        order,
        OrderStatus::Cancelled(String::from("changed my mind")),
        OrderStatus::Paid(500, Priority::Normal),
    ];

    println!("--- History ---");
    for entry in &history {
        println!("{}", entry.describe());
    }
}
