use std::fmt::Debug;
use std::fmt;
use std::fmt::Display;
use std::ops::{Add, Sub, Mul, Neg};

#[derive(Debug, PartialEq, Clone, Copy)]
struct Complex {
    real: f64,
    imag: f64,
}

impl Complex {
    fn new<T, U>(real: T, imag: U) -> Self
    where f64: From<T> + From<U>
    {
        let result = Self{real: T::into(real), imag: U::into(imag)};
        println!("{:?}", result);
        result
    }
    fn conjugate(&self) -> Self {
        Complex{real: self.real, imag: -(self.imag)}
    }
}


impl From<i32> for Complex {
    fn from(x: i32) -> Self {
        Complex{real: x as f64, imag: 0.0}
    }
}

impl From<f64> for Complex {
    fn from(x: f64) -> Self {
        Complex{real: x, imag: 0.0}
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self{real: self.real+other.real, imag: self.imag+other.imag}
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self{real: self.real-other.real, imag: self.imag-other.imag}
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let a = self.real;
        let b = self.imag;
        let c = other.real;
        let d = other.imag;
        Self{
            real: a*c - b*d,
            imag: a*d + b*c
        }
    }
}

impl Neg for Complex {
    type Output = Self;
    fn neg(self) -> Self {
        Self{
            real: -(self.real),
            imag: -(self.imag),
        }
    }
}

impl Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.real != 0.0 {
            if self.imag != 0.0 {
                if self.imag > 0.0 {
                    write!(f, "{}+{}i", self.real, self.imag)
                } else {
                    write!(f, "{}{}i", self.real, self.imag)
                }
            } else {
                write!(f, "{}", self.real)
            }
        } else {
            if self.imag != 0.0 {
                write!(f, "{}i", self.imag)
            } else {
                write!(f, "{}", 0)
            }
        }
    }
}

fn eq_rel(x: f64, y: f64) -> bool {
    (x - y).abs() < 0.001
}
// This is a macro that panics if 2 floats are not equal using an epsilon.
// You are not required to understand it yet, just to use it.
macro_rules! assert_eq_rel {
    ($x:expr, $y: expr) => {
        let x = $x as f64;
        let y = $y as f64;
        let r = eq_rel(x, y);
        assert!(r, "{} != {}", x, y);
    };
}

fn main() {
    let a = Complex::new(1.0, 2.0);
    assert_eq_rel!(a.real, 1);
    assert_eq_rel!(a.imag, 2);

    let b = Complex::new(2.0, 3);
    let c = a + b;
    assert_eq_rel!(c.real, 3);
    assert_eq_rel!(c.imag, 5);

    let d = c - a;
    assert_eq!(b, d);

    let e = (a * d).conjugate();
    assert_eq_rel!(e.imag, -7);

    let f = (a + b - d) * c;
    assert_eq!(f, Complex::new(-7, 11));

    // Note: .to_string() uses Display to format the type
    assert_eq!(Complex::new(1, 2).to_string(), "1+2i");
    assert_eq!(Complex::new(1, -2).to_string(), "1-2i");
    assert_eq!(Complex::new(0, 5).to_string(), "5i");
    assert_eq!(Complex::new(7, 0).to_string(), "7");
    assert_eq!(Complex::new(0, 0).to_string(), "0");

    //let h = Complex::new(-4, -5);
    //let i = h - (h + 5) * 2.0;
    //assert_eq_rel!(i.real, -6);

    //let j = -i + i;
    //assert_eq_rel!(j.real, 0);
    //assert_eq_rel!(j.imag, 0);

    println!("ok!");
}

