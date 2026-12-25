mod work;

fn main() {
    let jit = std::env::args().nth(1).is_some_and(|a| a == "jit");
    let (_, said) = work::everything(jit).expect("the spike works natively");
    println!("{said}");
}
