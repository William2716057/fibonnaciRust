fn main() {
    fibonnaci();
}

fn fibonnaci() {
    let n = 10;
    let mut a = 0;
    let mut b = 1;

    println!("Fibonacci up to {} terms:", n);
    for _ in 0..n {
        println!("{}", a);
        let temp = a;
        a = b;
        b = temp + b;
    }
}
