use triadic_one_bit::step;

fn trits(x: u8) -> [u8; 3] { [x%3,x/3%3,x/9] }
fn glyph(x: [u8;3]) -> u8 { x[0]+3*x[1]+9*x[2] }
fn inverse(x: u8) -> u8 { glyph(trits(x).map(|t| (3-t)%3)) }
fn delta(a:u8,b:u8)->u8 {
    let x=trits(a); let y=trits(b);
    glyph(core::array::from_fn(|i| (y[i]+3-x[i])%3))
}
fn directions()->Vec<u8> { (1..27).filter(|&x| x<inverse(x)).collect() }
fn width(k:usize)->usize { (usize::BITS-(k-1).leading_zeros()) as usize }
fn put(bits:&mut Vec<bool>,x:usize,n:usize) {
    for i in (0..n).rev() { bits.push((x>>i)&1!=0); }
}
fn take(bits:&[bool],pos:&mut usize,n:usize)->Option<usize> {
    let mut x=0;
    for _ in 0..n { x=2*x+usize::from(*bits.get(*pos)?); *pos+=1; }
    Some(x)
}
fn encode(rows:&[[u8;8]],bank:&[u8])->Vec<bool> {
    let mut bits=Vec::new();
    put(&mut bits,bank.len()-1,4);
    for &v in bank { put(&mut bits,v as usize,5); }
    for row in rows {
        put(&mut bits,row[0] as usize,5);
        for p in row.windows(2) {
            let d=delta(p[0],p[1]);
            if d==0 { put(&mut bits,0,1); }
            else if let Some(i)=bank.iter().position(|&v| d==v||d==inverse(v)) {
                put(&mut bits,2,2); put(&mut bits,i,width(bank.len()));
                put(&mut bits,usize::from(d==bank[i]),1);
            } else { put(&mut bits,3,2); put(&mut bits,p[1] as usize,5); }
        }
    }
    bits
}
fn decode(bits:&[bool],nrows:usize)->Option<Vec<[u8;8]>> {
    let mut pos=0;
    let k=take(bits,&mut pos,4)?+1;
    if k>13 { return None; }
    let mut bank=Vec::new();
    for _ in 0..k {
        let v=take(bits,&mut pos,5)? as u8;
        if !directions().contains(&v)||bank.contains(&v) { return None; }
        bank.push(v);
    }
    let mut rows=Vec::new();
    for _ in 0..nrows {
        let mut row=[0;8];
        row[0]=take(bits,&mut pos,5)? as u8;
        if row[0]>=27 { return None; }
        for i in 1..8 {
            row[i]=if take(bits,&mut pos,1)?==0 { row[i-1] }
            else if take(bits,&mut pos,1)?==1 { take(bits,&mut pos,5)? as u8 }
            else {
                let v=*bank.get(take(bits,&mut pos,width(k))?)?;
                let sign=take(bits,&mut pos,1)?==1;
                glyph(step(trits(row[i-1]),trits(v),sign)?)
            };
            if row[i]>=27 { return None; }
        }
        rows.push(row);
    }
    if pos==bits.len() { Some(rows) } else { None }
}
#[test]
fn all_pairs_and_banks() {
    let dirs=directions();
    assert_eq!(dirs.len(),13);
    let rows:Vec<[u8;8]>=(0..27).flat_map(|a| (0..27).map(move |b| [a,b,a,b,a,b,a,b])).collect();
    for k in 1..=13 {
        let bits=encode(&rows,&dirs[..k]);
        assert_eq!(decode(&bits,rows.len()),Some(rows.clone()));
        assert!(decode(&bits[..bits.len()-1],rows.len()).is_none());
        let mut extra=bits; extra.push(false);
        assert!(decode(&extra,rows.len()).is_none());
    }
}
#[test]
fn source_collective() {
    let path=std::path::Path::new("target/tritbit-source-rows.txt");
    if !path.exists() {
        assert!(std::env::var_os("CI").is_none(),"missing authenticated source rows");
        return;
    }
    let data=std::fs::read_to_string(path).unwrap();
    let rows:Vec<[u8;8]>=data.lines().map(|line| {
        let r:Vec<u8>=line.split_whitespace().map(|s|s.parse().unwrap()).collect();
        r.try_into().unwrap()
    }).collect();
    assert_eq!(rows.len(),1536);
    let train=&rows[..960];
    let mut counts=[0usize;27];
    for row in train { for p in row.windows(2) {
        let d=delta(p[0],p[1]); counts[d.min(inverse(d)) as usize]+=1;
    }}
    let mut bank=directions();
    bank.sort_by_key(|&d|(core::cmp::Reverse(counts[d as usize]),d));
    let best=(1..=13).min_by_key(|&k| (encode(train,&bank[..k]).len(),k)).unwrap();
    for (name,rs) in [("train",train),("validation",&rows[960..1248]),("test",&rows[1248..]),("all",&rows[..])] {
        for k in 1..=13 {
            let bits=encode(rs,&bank[..k]);
            assert_eq!(decode(&bits,rs.len()).as_deref(),Some(rs));
            let bytes=bits.len().div_ceil(8)+108+36;
            println!("{name} k={k} selected={} bits={} accounted_bytes={bytes}",k==best,bits.len());
        }
    }
}
