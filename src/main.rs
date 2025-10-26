#![warn(clippy::nursery)]

use rust_cyclomatic_complexity::{
    high_complexity::high_complexity, low_complexity::low_complexity,
};

fn main() {
    println!("{}", high_complexity(42));
    println!("{}", low_complexity(42));
}
