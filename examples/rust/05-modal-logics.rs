type World=[bool;2];
const W:[World;4]=[[false,false],[false,true],[true,false],[true,true]];
fn knows(agent: usize, w: World, prop: impl Fn(World)->bool)->bool {
    W.into_iter().filter(|v| v[agent]==w[agent]).all(prop)
}
fn main(){
    let w=[true,false];
    let p=|v:World|v[0];
    assert!(p(w) && knows(0,w,p) && !knows(1,w,p));
    assert!(!knows(1,w,|v|knows(0,v,p)));
    assert!(knows(1,w,|v|knows(0,v,p)==p(v)));
    println!("B knows A can tell whether p, but does not know that A knows p.");
}
