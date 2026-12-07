#![forbid(unsafe_code)]
pub fn step<const N: usize>(s: [u8; N], v: [u8; N], bit: bool) -> Option<[u8; N]> {
    if s.iter().chain(v.iter()).any(|&x| x > 2) || v.iter().all(|&x| x == 0) { return None; }
    Some(core::array::from_fn(|i| (s[i] + if bit {v[i]} else { (3-v[i])%3 })%3))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn inverse_60d() {
        let s = core::array::from_fn::<_,60,_>(|i| (i%3) as u8);
        let v = core::array::from_fn::<_,60,_>(|i| ((i+1)%3) as u8);
        for b in [false,true] {
            let t = step(s,v,b).unwrap();
            assert_ne!(t,s);
            assert_eq!(step(t,v,!b),Some(s));
        }
        assert_ne!(step(s,v,true),step(s,v,false));
    }
    #[test] fn rejects_invalid() {
        assert_eq!(step([3],[1],true),None);
        assert_eq!(step([0],[3],true),None);
        assert_eq!(step([0],[0],true),None);
    }
}
