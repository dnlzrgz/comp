use comp_macro::comp;

fn main() {
    let v: Vec<_> = comp![x * 2 for x in [1, 2, 3, 4] if x % 2 == 0].collect();
    println!("{v:?}");
}
