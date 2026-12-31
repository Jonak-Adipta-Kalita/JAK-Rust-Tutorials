fn main() {
    let width = 30;
    let height = 50;

    // let arr = area(width, height);
    // let arr = area((width, height));

    let rect = Rectangle {
        width: dbg!(6 * width),
        height,
    };
    // println!("{rect:#?}");
    dbg!(&rect);

    let arr = area(&rect);

    // no ownership errors coz... u32 implements the `Copy` trait
    println!("The area of the ({width} * 6, {height}) is {arr}");
}

// `width` & `height` are unrelated ;-; so... lets refactor tehe
// fn area(width: u32, height: u32) -> u32 {
//     width * height
// }

// `tuple` makes the clear relation but... we still need to guess which is width & which
// is height... lets refactorrr
// fn area(dimensions: (u32, u32)) -> u32 {
//     dimensions.0 * dimensions.1
// }

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn area(dimensions: &Rectangle) -> u32 {
    dimensions.width * dimensions.height
}
