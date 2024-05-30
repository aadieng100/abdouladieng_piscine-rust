#[derive(Debug)]
pub struct Circle {
    pub center: Point,
    pub radius: f64,
}

pub const PI: f64 = 3.14159265358979323846264338327950288_f64;

impl Circle {
    pub fn new(x: f64, y: f64, radius: f64) -> Self {
        return Circle {
            center: Point { x, y },
            radius,
        };
    }

    pub fn diameter(&self) -> f64 {
        self.radius * 2.0
    }

    pub fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }

    pub fn intersect(&self, c: &Circle) -> bool {
        let dis = self.center.distance(&c.center);
        (c.radius - self.radius).abs() < dis && dis < c.radius + self.radius
    }
}

#[derive(Debug)]
pub struct Point {
   pub x: f64,
   pub y: f64,
}

impl Point {
    pub fn distance(&self, other: &Point) -> f64 {
        ((other.x - self.x).powi(2) + (other.y - self.y).powi(2)).sqrt()
    }
}