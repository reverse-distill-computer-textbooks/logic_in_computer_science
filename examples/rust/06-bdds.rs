use std::collections::BTreeMap;
type Key=(usize,usize,usize);
struct Bdd { nodes: Vec<Key>, unique: BTreeMap<Key,usize> }
impl Bdd {
    fn build(&mut self, order: &[usize], mut a: [u8;4])->usize {
        let Some((&var,rest))=order.split_first() else {
            return (a[..2]==a[2..]) as usize;
        };
        a[var]=0;
        let low=self.build(rest,a);
        a[var]=1;
        let high=self.build(rest,a);
        if low==high {return low;}
        let key=(var,low,high);
        if let Some(&i)=self.unique.get(&key){return i;}
        let i=self.nodes.len()+2;
        self.nodes.push(key);
        self.unique.insert(key,i);
        i
    }
    fn eval(&self, mut node: usize, a: [u8;4])->bool {
        while node>=2 {
            let (var,low,high)=self.nodes[node-2];
            node=if a[var]==0 {low} else {high};
        }
        node==1
    }
}
fn main() {
    let mut sizes=vec![];
    for order in [[0,1,2,3],[0,2,1,3]] {
        let mut bdd=Bdd {nodes:vec![],unique:BTreeMap::new()};
        let root=bdd.build(&order,[0;4]);
        for i in 0_u8..16 {
            let a=std::array::from_fn(|j|(i>>j)&1);
            assert_eq!(bdd.eval(root,a),a[..2]==a[2..]);
        }
        sizes.push(bdd.nodes.len());
    }
    assert_eq!(sizes,vec![9,6]);
    println!("Nonterminal nodes (grouped, interleaved): {sizes:?}");
}
