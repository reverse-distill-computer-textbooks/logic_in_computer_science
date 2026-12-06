fn counter(premise: impl Fn(bool,bool)->bool, goal: impl Fn(bool,bool)->bool) -> Option<(bool,bool)> {
    for a in [false,true] { for b in [false,true] {
        if premise(a,b) && !goal(a,b) { return Some((a,b)); }
    }}
    None
}
fn main() {
    assert_eq!(counter(|p,q| p && (!p || q),|_,q|q),None);
    assert_eq!(counter(|_,q|q,|p,_|p),Some((false,true)));
    assert_eq!(counter(|_,_|false,|p,_|p),None);
    println!("Invalid converse has p=false, q=true; modus ponens has no countermodel.");
}
