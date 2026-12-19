use comp_macro::comp;

#[test]
fn evens_doubled() {
    let v: Vec<i32> = comp![x * 2 for x in [1, 2, 3, 4] if x % 2 == 0].collect();
    assert_eq!(v, vec![4, 8]);
}
