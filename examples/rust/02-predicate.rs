fn forall_exists(d: &[u8], r: impl Fn(u8,u8)->bool) -> bool {
    d.iter().all(|&x|d.iter().any(|&y|r(x,y)))
}
fn exists_forall(d: &[u8], r: impl Fn(u8,u8)->bool) -> bool {
    d.iter().any(|&y|d.iter().all(|&x|r(x,y)))
}
fn main() {
    let ne=|x,y|x!=y;
    assert!(forall_exists(&[0,1],ne));
    assert!(!exists_forall(&[0,1],ne));
    assert!(!forall_exists(&[0],ne));
    assert!(exists_forall(&[0,1],|_,y|y==0));
    println!("Pointwise witnesses exist, but no one witness works for all objects.");
}
