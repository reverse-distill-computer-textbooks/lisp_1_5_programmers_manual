//! Reachability in a three-cell teaching heap, not a runtime GC.
type Heap = [[usize;2];3];
fn mark(h:&Heap,roots:u8)->u8 {
    let mut seen=0;
    let mut pending:Vec<_>=(0..3).filter(|&i|roots>>i&1!=0).collect();
    while let Some(i)=pending.pop() {
        if seen>>i&1!=0 {continue;}
        seen|=1<<i;
        pending.extend(h[i].into_iter().filter(|&j|j!=3));
    }
    seen
}

fn check()->usize {
    for mut code in 0..4096 {
        let h:Heap=std::array::from_fn(|_| std::array::from_fn(|_|{let s=code%4;code/=4;s}));
        let mut reach:[[bool;3];3]=std::array::from_fn(|i|std::array::from_fn(|j|i==j||h[i].contains(&j)));
        for k in 0..3 {for i in 0..3 {for j in 0..3 {
            reach[i][j]|=reach[i][k]&&reach[k][j];
        }}}
        for roots in 0..8 {
            let wanted=(0..3).filter(|&j|(0..3).any(|i|roots>>i&1!=0&&reach[i][j]))
                .fold(0,|m,j|m|1<<j);
            assert_eq!(mark(&h,roots),wanted);
        }
    }
    4096*8
}
fn main(){
    println!("heap/root fixtures: {}",check());
    let kept=mark(&[[1,3],[0,3],[2,3]],1);
    println!("kept={kept:03b}; swept={:03b}",7^kept);
}
#[test]
fn cyclic_heaps_and_empty_root_sets(){ assert_eq!(check(),32768); }
