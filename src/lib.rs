#![forbid(unsafe_code)]
extern crate alloc;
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

/// Infer one shared nonzero direction vector from observed state transitions.
/// The first observed transition defines the canonical positive orientation.
/// Each subsequent transition must equal that vector or its modular inverse.
/// Returned bools are the observed orientations relative to the canonical vector.
pub fn infer_shared_direction<const N: usize>(
    samples: &[([u8; N], [u8; N])],
) -> Option<([u8; N], alloc::vec::Vec<bool>)> {
    if N == 0 || samples.is_empty() { return None; }
    let mut deltas = alloc::vec::Vec::with_capacity(samples.len());
    for (from, to) in samples {
        if from.iter().chain(to.iter()).any(|&x| x > 2) { return None; }
        let delta = core::array::from_fn(|i| (to[i] + 3 - from[i]) % 3);
        if delta.iter().all(|&x| x == 0) { return None; }
        deltas.push(delta);
    }
    let direction = deltas[0];
    let inverse = core::array::from_fn(|i| (3 - direction[i]) % 3);
    let mut orientations = alloc::vec::Vec::with_capacity(deltas.len());
    for delta in deltas {
        if delta == direction {
            orientations.push(true);
        } else if delta == inverse {
            orientations.push(false);
        } else {
            return None;
        }
    }
    Some((direction, orientations))
}

#[cfg(test)]
mod discovery_tests {
    use super::*;
    #[test]
    fn discovers_shared_60d_direction() {
        let v = core::array::from_fn::<_,60,_>(|i| ((i+1)%3) as u8);
        let s0 = core::array::from_fn::<_,60,_>(|i| (i%3) as u8);
        let s1 = step(s0,v,true).unwrap();
        let s2 = step(s1,v,false).unwrap();
        let s3 = step(s2,v,true).unwrap();
        let samples = [(s0,s1),(s1,s2),(s2,s3)];
        let (found, bits) = infer_shared_direction(&samples).unwrap();
        assert_eq!(found,v);
        assert_eq!(bits,alloc::vec![true,false,true]);
    }
    #[test]
    fn rejects_incompatible_laws_and_invalid_states() {
        let samples = [([0u8,0],[1,0]),([1,0],[1,1])];
        assert!(infer_shared_direction(&samples).is_none());
        let invalid = [([0u8,0],[1,3])];
        assert!(infer_shared_direction(&invalid).is_none());
        let stay = [([1u8,2],[1,2])];
        assert!(infer_shared_direction(&stay).is_none());
        let empty: [([u8;2],[u8;2]);0] = [];
        assert!(infer_shared_direction(&empty).is_none());
    }
}

/// Net orientation of a command stream, in Z/3Z.
pub fn net_orientation(bits: &[bool]) -> u8 {
    bits.iter().fold(0, |a, &b| (a + if b { 1 } else { 2 }) % 3)
}

/// Apply a net orientation, including the identity (zero).
pub fn jump<const N: usize>(s: [u8; N], v: [u8; N], a: u8) -> Option<[u8; N]> {
    if a > 2 || s.iter().chain(v.iter()).any(|&x| x > 2)
        || v.iter().all(|&x| x == 0) {
        return None;
    }
    Some(core::array::from_fn(|i| (s[i] + a * v[i]) % 3))
}

#[cfg(test)]
mod jump_tests {
    use super::*;

    #[test]
    fn exhaustive_endpoint_and_split_composition() {
        let s = [0, 1, 2];
        let v = [1, 2, 0];
        for n in 0..=12 {
            for mask in 0..(1u32 << n) {
                let bits: alloc::vec::Vec<bool> =
                    (0..n).map(|i| mask & (1 << i) != 0).collect();
                let end = bits.iter().fold(s, |x, &b| step(x, v, b).unwrap());
                let a = net_orientation(&bits);
                assert_eq!(jump(s, v, a), Some(end));
                assert_eq!(jump(end, v, (3 - a) % 3), Some(s));
                for k in 0..=bits.len() {
                    let left = net_orientation(&bits[..k]);
                    let right = net_orientation(&bits[k..]);
                    assert_eq!((left + right) % 3, a);
                    assert_eq!(jump(jump(s, v, left).unwrap(), v, right), Some(end));
                }
            }
        }
    }

    #[test]
    fn invalid_jump_and_identity() {
        assert_eq!(jump([0], [1], 0), Some([0]));
        assert_eq!(jump([0], [1], 3), None);
        assert_eq!(jump([3], [1], 0), None);
        assert_eq!(jump([0], [3], 0), None);
        assert_eq!(jump([0], [0], 0), None);
    }
}

pub mod omega;
pub mod z3gauge;
