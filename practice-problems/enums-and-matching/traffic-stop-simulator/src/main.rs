use std::io::{self, Write};

#[derive(Debug)]
enum Light {
    Red,
    Yellow,
    Green,
}

impl Light {
    fn duration(&self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Green => 25,
            Light::Yellow => 5,
        }
    }

    fn action(&self) -> &str {
        match self {
            Light::Red => "Stop",
            Light::Green => "Go",
            Light::Yellow => "Slow Down",
        }
    }

    fn next(&self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }
}

fn main() {
    let mut light = Light::Red;
    let mut time = 0;

    for _ in 0..9 {
        let mut duration = light.duration();

        if let Light::Red = light {
            let mut read_p = String::new();
            print!(">> ");
            io::stdout().flush().expect("Failed to flush stdout");
            io::stdin()
                .read_line(&mut read_p)
                .expect("Failed to read line");

            read_p = read_p.trim().to_string();

            if read_p == "p" {
                duration += 15;
            }
        }

        println!(
            "t={}s {:?}: {} ({}s)",
            time,
            light,
            light.action(),
            duration
        );
        time += duration;
        light = light.next();

        println!();
    }

    println!("Total: {}s", time);
}
