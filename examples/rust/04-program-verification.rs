fn sum_by_loop(n: u32)->u32 {
    assert!(n<=64);
    let (mut i,mut total)=(0_u32,0_u32);
    let expected=|v:u32|v*v.saturating_sub(1)/2;
    assert_eq!(total,expected(i));
    while i<n {
        let old=n-i;
        total+=i;
        i+=1;
        assert!(i<=n && n-i<old);
        assert_eq!(total,expected(i));
    }
    assert_eq!(i,n);
    assert_eq!(total,expected(n));
    total
}
fn main() {
    for n in 0..=64 {assert_eq!(sum_by_loop(n),(0..n).sum());}
    println!("Invariant and ranking assertions passed on inputs 0..64.");
}
