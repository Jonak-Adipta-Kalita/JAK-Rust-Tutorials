fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        let result = loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break remaining;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        };

        println!("result = {result}");

        count += 1;
    }
    println!("End count = {count}");
}
