#[derive(Debug)]
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

fn area(shape: &Shape) -> f64 {
    // `match` must cover every possible variant, so the compiler helps prevent
    // forgotten cases when an enum gains a new variant.
    match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
    }
}

fn main() {
    for light in [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green] {
        let instruction = match &light {
            TrafficLight::Red => "stop",
            TrafficLight::Yellow => "prepare to stop",
            TrafficLight::Green => "go",
        };
        println!("{light:?}: {instruction}");

        // `if let` is a compact match when only one pattern matters.
        if let TrafficLight::Yellow = light {
            println!("The light is changing.");
        }
    }

    for shape in [
        Shape::Circle { radius: 2.0 },
        Shape::Rectangle {
            width: 4.0,
            height: 3.0,
        },
    ] {
        println!("{shape:?} has area {}", area(&shape));
    }
}
