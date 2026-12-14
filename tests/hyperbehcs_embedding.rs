use triadic_one_bit::omega::Omega;
fn embed(mut x:u16)->Option<[u8;7]> {
    if x>=1024 { return None; }
    Some(core::array::from_fn(|_| { let t=(x%3) as u8; x/=3; t }))
}
fn recover(t:[u8;7])->Option<u16> {
    if t.iter().any(|&x|x>2) { return None; }
    let x=t.iter().rev().fold(0u16,|a,&b|3*a+u16::from(b));
    (x<1024).then_some(x)
}
#[test]
fn complete_glyph_domain() {
    for x in 0..1024 { assert_eq!(recover(embed(x).unwrap()),Some(x)); }
    for x in 0..2187u16 {
        let mut n=x;
        let t=core::array::from_fn(|_| {let r=(n%3) as u8;n/=3;r});
        assert_eq!(recover(t),(x<1024).then_some(x));
    }
    assert!(embed(1024).is_none());
    assert!(recover([3;7]).is_none());
}
fn selector(x:[u16;60])->[u8;420] {
    core::array::from_fn(|i|embed(x[i/7]).unwrap()[i%7])
}
#[test]
fn selector_endpoint_bridge() {
    let start=selector(core::array::from_fn(|i|((i*17)%1024) as u16));
    let mut current=start;
    let mut omega=Omega::<420>::identity();
    for j in 1..=1024 {
        let next=selector(core::array::from_fn(|i|((i*17+j*31)%1024) as u16));
        let delta=core::array::from_fn(|i|(next[i]+3-current[i])%3);
        omega=omega.combine(Omega::command(delta,true).unwrap()).unwrap();
        current=next;
        assert_eq!(omega.apply(start),Some(current));
        for group in current.chunks_exact(7) {
            assert!(recover(group.try_into().unwrap()).is_some());
        }
    }
    assert_eq!(omega.inverse().apply(current),Some(start));
}
