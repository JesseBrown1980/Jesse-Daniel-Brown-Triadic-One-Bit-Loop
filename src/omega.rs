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
