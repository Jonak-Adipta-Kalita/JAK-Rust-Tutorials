fn main() {
    let width = 30;
    let height = 50;

    let arr = area(width, height);

    // no ownership errors coz... u32 implements the `Copy` trait
    println!("The area of the ({width}, {height}) is {arr}");
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}
