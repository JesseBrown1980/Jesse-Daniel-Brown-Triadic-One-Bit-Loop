//! Exact endpoint summaries, not history compression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Omega<const N: usize> {
    displacement: [u8; N],
    commands: u64,
}
impl<const N: usize> Omega<N> {
    pub fn identity() -> Self {
        Self { displacement: [0; N], commands: 0 }
    }
    pub fn command(v: [u8; N], forward: bool) -> Option<Self> {
        if v.iter().any(|&x| x > 2) || v.iter().all(|&x| x == 0) {
            return None;
        }
        Some(Self { displacement: v.map(|x| if forward { x } else { (3-x)%3 }), commands: 1 })
    }
    pub fn combine(self, other: Self) -> Option<Self> {
        Some(Self {
            displacement: core::array::from_fn(|i| (self.displacement[i]+other.displacement[i])%3),
            commands: self.commands.checked_add(other.commands)?,
        })
    }
    pub fn inverse(self) -> Self {
        Self { displacement: self.displacement.map(|x| (3-x)%3), commands: self.commands }
    }
    pub fn apply(self, state: [u8; N]) -> Option<[u8; N]> {
        if state.iter().any(|&x| x > 2) { return None; }
        Some(core::array::from_fn(|i| (state[i]+self.displacement[i])%3))
    }
    pub fn displacement(self) -> [u8; N] { self.displacement }
    pub fn commands(self) -> u64 { self.commands }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sixty_dimensional_composition() {
        let start = core::array::from_fn::<_,60,_>(|i| (i%3) as u8);
        let mut direct = start;
        let mut left = Omega::identity();
        let mut right = Omega::identity();
        for j in 0..4096 {
            let v = core::array::from_fn(|i| if i==j%60 { 1 } else { ((i+j)%3) as u8 });
            let sign = j%5<2;
            direct = crate::step(direct,v,sign).unwrap();
            let cmd = Omega::command(v,sign).unwrap();
            if j<2048 { left=left.combine(cmd).unwrap(); }
            else { right=right.combine(cmd).unwrap(); }
        }
        let total=left.combine(right).unwrap();
        assert_eq!(total.commands(),4096);
        assert_eq!(total.apply(start),Some(direct));
        assert_eq!(total.inverse().apply(direct),Some(start));
        assert_eq!(left.combine(right),right.combine(left));
        assert_eq!(total.combine(total.inverse()).unwrap().displacement(),[0;60]);
    }
    #[test]
    fn invalid_and_overflow() {
        assert!(Omega::command([0],true).is_none());
        assert!(Omega::command([3],true).is_none());
        assert!(Omega::<1>::identity().apply([3]).is_none());
        let full=Omega { displacement:[0], commands:u64::MAX };
        assert!(full.combine(Omega::command([1],true).unwrap()).is_none());
    }
    #[test]
    fn distinct_histories_same_endpoint() {
        let a=Omega::command([1,0,0],true).unwrap();
        let b=Omega::command([0,1,0],true).unwrap();
        assert_eq!(a.combine(b),b.combine(a));
        assert_ne!(a,b);
    }
}

impl Omega<60> {
    /// Canonical 12-byte base-243 displacement plus little-endian u64 count.
    pub fn pack(self) -> [u8; 20] {
        let mut out = [0; 20];
        for (slot, group) in out[..12].iter_mut().zip(self.displacement.chunks_exact(5)) {
            *slot = group.iter().rev().fold(0u8, |a, &t| a*3+t);
        }
        out[12..].copy_from_slice(&self.commands.to_le_bytes());
        out
    }
    pub fn unpack(bytes: &[u8]) -> Option<Self> {
        if bytes.len()!=20 { return None; }
        let mut displacement=[0;60];
        for (&byte, group) in bytes[..12].iter().zip(displacement.chunks_exact_mut(5)) {
            if byte>=243 { return None; }
            let mut x=byte;
            for t in group { *t=x%3; x/=3; }
        }
        let commands=u64::from_le_bytes(bytes[12..].try_into().ok()?);
        if commands==0 && displacement.iter().any(|&x| x!=0) { return None; }
        if commands==1 && displacement.iter().all(|&x| x==0) { return None; }
        Some(Self { displacement, commands })
    }
}
#[cfg(test)]
mod packing_tests {
    use super::*;
    #[test]
    fn every_group_value_and_position() {
        for position in 0..12 {
            for value in 0..=255u8 {
                let mut packet=[0;20];
                packet[12]=2;
                packet[position]=value;
                if value<243 {
                    let decoded=Omega::unpack(&packet).unwrap();
                    assert_eq!(decoded.pack(),packet);
                } else { assert!(Omega::unpack(&packet).is_none()); }
            }
        }
    }
    #[test]
    fn composed_packet_replay() {
        let mut total=Omega::<60>::identity();
        let start=[2;60];
        let mut direct=start;
        for j in 0..4096 {
            let v=core::array::from_fn(|i| if i==j%60 {1} else {((i+j)%3) as u8});
            let sign=j%7<3;
            direct=crate::step(direct,v,sign).unwrap();
            total=total.combine(Omega::command(v,sign).unwrap()).unwrap();
            total=Omega::unpack(&total.pack()).unwrap();
            assert_eq!(total.apply(start),Some(direct));
        }
        assert_eq!(total.inverse().apply(direct),Some(start));
        assert_eq!(total.commands(),4096);
        assert!(Omega::unpack(&total.pack()[..19]).is_none());
        assert_eq!(Omega::unpack(&[0;20]),Some(Omega::identity()));
        let mut invalid=[0;20]; invalid[0]=1;
        assert!(Omega::unpack(&invalid).is_none());
        invalid[0]=0; invalid[12]=1;
        assert!(Omega::unpack(&invalid).is_none());
        let max=Omega { displacement:[2;60],commands:u64::MAX };
        assert_eq!(Omega::unpack(&max.pack()),Some(max));
    }
}
