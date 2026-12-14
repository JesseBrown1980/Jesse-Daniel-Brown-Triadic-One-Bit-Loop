use triadic_one_bit::omega::Omega;
#[test]
fn export_receipt_fixture() {
    let mut omega=Omega::<60>::identity();
    let start=[2;60];
    let mut direct=start;
    for j in 0..4096 {
        let v=core::array::from_fn(|i| if i==j%60 {1} else {((i+j)%3) as u8});
        let sign=j%7<3;
        direct=triadic_one_bit::step(direct,v,sign).unwrap();
        omega=omega.combine(Omega::command(v,sign).unwrap()).unwrap();
    }
    assert_eq!(omega.apply(start),Some(direct));
    std::fs::create_dir_all("target").unwrap();
    std::fs::write("target/omega-packet.bin",omega.pack()).unwrap();
}
