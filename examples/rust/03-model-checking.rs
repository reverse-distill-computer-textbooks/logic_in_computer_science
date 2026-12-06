const EDGES: [&[u8];4] = [&[1,2],&[1],&[3],&[3]];
fn pre(set: u8, all: bool) -> u8 {
    let mut out=0;
    for (i,succ) in EDGES.iter().enumerate() {
        let mut xs=succ.iter().map(|&t|set&(1<<t)!=0);
        if if all {xs.all(|x|x)} else {xs.any(|x|x)} {out|=1<<i;}
    }
    out
}
fn fixed(mut seed: u8, step: impl Fn(u8)->u8) -> u8 {
    loop {
        let after=step(seed);
        if after==seed {return seed;}
        seed=after;
    }
}
fn main() {
    let grant=1<<3;
    let ef=fixed(0,|x|grant|pre(x,false));
    let af=fixed(0,|x|grant|pre(x,true));
    let eg=fixed(15,|x|(15^grant)&pre(x,false));
    assert_eq!((ef,af,eg),(0b1101,0b1100,0b0011));
    assert_eq!(eg,15^af);
    println!("Grant is possible but not inevitable from state 0.");
}
