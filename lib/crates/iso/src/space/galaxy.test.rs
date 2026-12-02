use super::*;

#[test]
fn same_seed_same_systems() {
    let a = Galaxy::from_seed(42);
    let b = Galaxy::from_seed(42);
    for i in 0..10 {
        assert_eq!(a.system(SystemId(i)), b.system(SystemId(i)));
    }
}

#[test]
fn different_seed_or_id_differs() {
    let g = Galaxy::from_seed(42);
    assert_ne!(g.system(SystemId(0)), g.system(SystemId(1)));
    assert_ne!(
        g.system(SystemId(0)),
        Galaxy::from_seed(43).system(SystemId(0))
    );
}

#[test]
fn gate_chain_advances() {
    let g = Galaxy::from_seed(1);
    assert_eq!(g.next(g.home()), SystemId(1));
    assert_eq!(g.next(SystemId(u32::MAX)), SystemId(0));
}
