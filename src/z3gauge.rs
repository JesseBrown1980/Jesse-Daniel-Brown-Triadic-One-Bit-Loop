//! Z3 lattice gauge entanglement, built on the one-bit gauge move.
//!
//! Links of an L x L torus carry values in Z/3Z. The gauge move at a site is
//! this crate's `step(state, v_star, bit)`: `v_star` puts 1 on the two links
//! leaving the site and 2 on the two links arriving, so one bit chooses the
//! forward or reverse move and the move never stays. `jump(state, v_star, a)`
//! with a in {0, 1, 2} is hold, forward and reverse. The Gauss law averages
//! over exactly those three, so it includes the hold that the one-bit code
//! keeps outside.
//!
//! Exact results, all in integers:
//! * every region of the deconfined vacuum (the Z3 toric code) has
//!   entanglement (Gauss bonds cut by its boundary) - 1 trits;
//! * the Kitaev-Preskill combination keeps -1 trit there, and 0 in the
//!   confined vacuum and in the pixel product state;
//! * the missing trit is the global hold: the same jump at every site
//!   changes nothing.
//!
//! Entanglement is |A| - dim S_A trits for these stabilizer states, an F3 rank
//! computation; a brute-force superposition over the gauge orbit, generated
//! with `jump`, checks it with exact integer Gram matrices at L = 2 and 3.
//! No floating point.

use crate::omega::Omega;
use crate::{jump, step};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_L: usize = 8;

/// Links, stars, plaquettes and Wilson loops of the periodic square lattice.
pub struct Lattice {
    pub l: usize,
    pub n: usize,
    pub stars: Vec<Vec<u8>>,
    pub plaqs: Vec<Vec<u8>>,
    pub loop_x: Vec<u8>,
    pub loop_y: Vec<u8>,
    /// Doubled link midpoints (integers).
    pub mid2: Vec<(i64, i64)>,
}

impl Lattice {
    pub fn new(l: usize) -> Option<Self> {
        if !(2..=MAX_L).contains(&l) {
            return None;
        }
        let n = 2 * l * l;
        let wrap = |a: isize| a.rem_euclid(l as isize) as usize;
        let h = |x: isize, y: isize| 2 * (wrap(y) * l + wrap(x));
        let v = |x: isize, y: isize| 2 * (wrap(y) * l + wrap(x)) + 1;
        let vector = |entries: &[(usize, u8)]| {
            let mut w = vec![0u8; n];
            for &(i, c) in entries {
                w[i] = (w[i] + c) % 3;
            }
            w
        };
        let mut stars = Vec::with_capacity(l * l);
        let mut plaqs = Vec::with_capacity(l * l);
        for y in 0..l as isize {
            for x in 0..l as isize {
                stars.push(vector(&[(h(x, y), 1), (v(x, y), 1), (h(x - 1, y), 2), (v(x, y - 1), 2)]));
                plaqs.push(vector(&[(h(x, y), 1), (v(x + 1, y), 1), (h(x, y + 1), 2), (v(x, y), 2)]));
            }
        }
        let loop_x = vector(&(0..l as isize).map(|t| (h(t, 0), 1)).collect::<Vec<_>>());
        let loop_y = vector(&(0..l as isize).map(|t| (v(0, t), 1)).collect::<Vec<_>>());
        let mut mid2 = vec![(0, 0); n];
        for y in 0..l {
            for x in 0..l {
                mid2[h(x as isize, y as isize)] = (2 * x as i64 + 1, 2 * y as i64);
                mid2[v(x as isize, y as isize)] = (2 * x as i64, 2 * y as i64 + 1);
            }
        }
        Some(Self { l, n, stars, plaqs, loop_x, loop_y, mid2 })
    }

    /// Every star commutes with every plaquette and loop: sum a_i b_i = 0 mod 3.
    pub fn commutation(&self) -> bool {
        let dot = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(&x, &y)| x as u32 * y as u32).sum::<u32>() % 3;
        self.stars.iter().all(|s| {
            self.plaqs.iter().all(|p| dot(s, p) == 0) && dot(s, &self.loop_x) == 0 && dot(s, &self.loop_y) == 0
        })
    }

    /// Gauss bonds (stars) cut by the boundary of a region.
    pub fn cut_stars(&self, region: &[bool]) -> usize {
        self.stars
            .iter()
            .filter(|s| {
                let inside = s.iter().zip(region).any(|(&c, &r)| c != 0 && r);
                let outside = s.iter().zip(region).any(|(&c, &r)| c != 0 && !r);
                inside && outside
            })
            .count()
    }
}

/// Rank over F3 by Gaussian elimination.
pub fn f3_rank(rows: &[Vec<u8>]) -> usize {
    let mut m: Vec<Vec<u8>> = rows.iter().map(|r| r.iter().map(|&x| x % 3).collect()).collect();
    let width = m.first().map_or(0, Vec::len);
    let mut rank = 0;
    for col in 0..width {
        let Some(p) = (rank..m.len()).find(|&i| m[i][col] != 0) else { continue };
        m.swap(rank, p);
        let inv = if m[rank][col] == 1 { 1 } else { 2 };
        for x in m[rank].iter_mut() {
            *x = (*x * inv) % 3;
        }
        for i in 0..m.len() {
            if i != rank && m[i][col] != 0 {
                let f = m[i][col];
                let pivot = m[rank].clone();
                for (x, &y) in m[i].iter_mut().zip(&pivot) {
                    *x = (*x + 3 * 3 - f * y) % 3;
                }
            }
        }
        rank += 1;
    }
    rank
}

/// A CSS stabilizer state over F3: independent X-type and Z-type generators.
pub struct Css {
    pub n: usize,
    pub x: Vec<Vec<u8>>,
    pub z: Vec<Vec<u8>>,
}

fn unit(n: usize, i: usize) -> Vec<u8> {
    let mut w = vec![0u8; n];
    w[i] = 1;
    w
}

impl Css {
    /// Deconfined vacuum: all stars but one, all plaquettes but one, two loops.
    pub fn toric(lat: &Lattice) -> Self {
        let mut z = lat.plaqs[..lat.plaqs.len() - 1].to_vec();
        z.push(lat.loop_x.clone());
        z.push(lat.loop_y.clone());
        Self { n: lat.n, x: lat.stars[..lat.stars.len() - 1].to_vec(), z }
    }
    /// Confined vacuum: X on every link.
    pub fn electric(lat: &Lattice) -> Self {
        Self { n: lat.n, x: (0..lat.n).map(|i| unit(lat.n, i)).collect(), z: Vec::new() }
    }
    /// Pixel product state: Z on every link, no bonds.
    pub fn pixels(lat: &Lattice) -> Self {
        Self { n: lat.n, x: Vec::new(), z: (0..lat.n).map(|i| unit(lat.n, i)).collect() }
    }
    pub fn is_pure(&self) -> bool {
        f3_rank(&self.x) == self.x.len() && f3_rank(&self.z) == self.z.len() && self.x.len() + self.z.len() == self.n
    }
    fn in_span(gens: &[Vec<u8>], w: &[u8]) -> bool {
        let mut with = gens.to_vec();
        with.push(w.to_vec());
        f3_rank(&with) == f3_rank(gens)
    }
    pub fn gauss_law(&self, lat: &Lattice) -> bool {
        lat.stars.iter().all(|s| Self::in_span(&self.x, s))
    }
    fn inside(gens: &[Vec<u8>], region: &[bool]) -> usize {
        let restricted: Vec<Vec<u8>> = gens
            .iter()
            .map(|g| g.iter().zip(region).filter(|(_, &r)| !r).map(|(&c, _)| c).collect())
            .collect();
        gens.len() - f3_rank(&restricted)
    }
    /// Entanglement of a link region in trits: |A| - dim S_A.
    pub fn entropy_trits(&self, region: &[bool]) -> usize {
        region.iter().filter(|&&r| r).count() - Self::inside(&self.x, region) - Self::inside(&self.z, region)
    }
}

/// Three sectors of a disk around a plaquette centre, split by integer rays.
pub fn kp_regions(lat: &Lattice, r: i64) -> [Vec<bool>; 3] {
    let c = lat.l as i64 + 1;
    let rays = [(0i64, 1i64), (-7, -4), (7, -4)];
    let cross = |a: (i64, i64), b: (i64, i64)| a.0 * b.1 - a.1 * b.0;
    let mut out = [vec![false; lat.n], vec![false; lat.n], vec![false; lat.n]];
    for (link, &(px, py)) in lat.mid2.iter().enumerate() {
        let d = (px - c, py - c);
        if d.0 * d.0 + d.1 * d.1 > 4 * r * r {
            continue;
        }
        let sector = (0..3).find(|&k| cross(rays[k], d) >= 0 && cross(d, rays[(k + 1) % 3]) > 0).unwrap_or(0);
        out[sector][link] = true;
    }
    out
}

fn union(a: &[bool], b: &[bool]) -> Vec<bool> {
    a.iter().zip(b).map(|(&x, &y)| x || y).collect()
}

/// The seven regions of the Kitaev-Preskill combination.
pub fn kp_unions(r: &[Vec<bool>; 3]) -> [Vec<bool>; 7] {
    let ab = union(&r[0], &r[1]);
    [r[0].clone(), r[1].clone(), r[2].clone(), ab.clone(), union(&r[1], &r[2]), union(&r[0], &r[2]), union(&ab, &r[2])]
}

/// Kitaev-Preskill combination; returns the seven entropies and S_topo (trits).
pub fn topological_trits(state: &Css, r: &[Vec<bool>; 3]) -> ([usize; 7], i64) {
    let u = kp_unions(r);
    let s: [usize; 7] = core::array::from_fn(|i| state.entropy_trits(&u[i]));
    let t = s[0] as i64 + s[1] as i64 + s[2] as i64 - s[3] as i64 - s[4] as i64 - s[5] as i64 + s[6] as i64;
    (s, t)
}

/// Wilson-loop content readable inside a region (0: the global sectors look identical).
pub fn loop_content(lat: &Lattice, region: &[bool]) -> usize {
    let toric = Css::toric(lat);
    let plaqs = lat.plaqs[..lat.plaqs.len() - 1].to_vec();
    Css::inside(&toric.z, region) - Css::inside(&plaqs, region)
}

fn to_array<const N: usize>(w: &[u8]) -> [u8; N] {
    core::array::from_fn(|i| w[i])
}

/// The tritbit correspondence on an N = 2 L^2 link register.
/// Returns (moves checked, global holds checked, omega stream length).
pub fn gauge_move_checks<const N: usize>(lat: &Lattice) -> Option<(usize, usize, usize)> {
    if lat.n != N {
        return None;
    }
    let start: [u8; N] = core::array::from_fn(|i| (i * 7 % 3) as u8);
    let mut moves = 0;
    for s in &lat.stars {
        let v = to_array::<N>(s);
        for bit in [false, true] {
            let t = step(start, v, bit)?;
            if t == start || step(t, v, !bit)? != start {
                return None;
            }
            moves += 1;
        }
        let views = [jump(start, v, 0)?, jump(start, v, 1)?, jump(start, v, 2)?];
        if views[0] != start || views[1] != step(start, v, true)? || views[2] != step(start, v, false)? {
            return None;
        }
        if views[0] == views[1] || views[1] == views[2] || views[0] == views[2] {
            return None;
        }
    }
    let mut holds = 0;
    for a in 1..3u8 {
        let mut x = start;
        for s in &lat.stars {
            x = jump(x, to_array::<N>(s), a)?;
        }
        if x != start {
            return None;
        }
        holds += 1;
    }
    // A command stream of star moves: its Omega endpoint equals direct stepping,
    // and the reversed history reaches the same endpoint.
    let mut direct = start;
    let mut total = Omega::<N>::identity();
    let mut reversed = Omega::<N>::identity();
    let mut cmds = Vec::new();
    let mut seed: u32 = 0x9e37_79b9;
    for _ in 0..600 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let site = (seed as usize >> 3) % lat.stars.len();
        let bit = seed & 1 == 1;
        let v = to_array::<N>(&lat.stars[site]);
        direct = step(direct, v, bit)?;
        let c = Omega::command(v, bit)?;
        total = total.combine(c)?;
        cmds.push(c);
    }
    for c in cmds.iter().rev() {
        reversed = reversed.combine(*c)?;
    }
    if total.apply(start)? != direct || reversed.apply(start)? != direct || total.inverse().apply(direct)? != start {
        return None;
    }
    Some((moves, holds, cmds.len()))
}

/// Brute force: the deconfined vacuum as a uniform superposition over the gauge
/// orbit of the all-zero register, generated with `jump`. For each region the
/// integer Gram matrix G of the configurations must satisfy G^2 = c G exactly,
/// and tr G / c must be 3^S with S the F3 entropy. Returns (orbit, regions agreeing).
pub fn brute_force<const N: usize>(lat: &Lattice, regions: &[Vec<bool>]) -> Option<(usize, usize)> {
    if lat.n != N {
        return None;
    }
    let mut orbit: BTreeSet<[u8; N]> = BTreeSet::new();
    orbit.insert([0u8; N]);
    for s in &lat.stars {
        let v = to_array::<N>(s);
        let mut add = Vec::new();
        for o in &orbit {
            add.push(jump(*o, v, 1)?);
            add.push(jump(*o, v, 2)?);
        }
        orbit.extend(add);
    }
    for p in &lat.plaqs {
        if orbit.iter().any(|o| o.iter().zip(p).map(|(&a, &b)| a as u32 * b as u32).sum::<u32>() % 3 != 0) {
            return None;
        }
    }
    let toric = Css::toric(lat);
    let mut agree = 0;
    for region in regions {
        let mut rows: BTreeMap<Vec<u8>, Vec<Vec<u8>>> = BTreeMap::new();
        for o in &orbit {
            let key: Vec<u8> = o.iter().zip(region).filter(|(_, &r)| r).map(|(&x, _)| x).collect();
            let rest: Vec<u8> = o.iter().zip(region).filter(|(_, &r)| !r).map(|(&x, _)| x).collect();
            rows.entry(key).or_default().push(rest);
        }
        let lists: Vec<Vec<Vec<u8>>> = rows
            .into_values()
            .map(|mut v| {
                v.sort();
                v
            })
            .collect();
        let k = lists.len();
        let mut g = vec![0u64; k * k];
        for i in 0..k {
            for j in 0..k {
                g[i * k + j] = lists[i].iter().filter(|b| lists[j].binary_search(b).is_ok()).count() as u64;
            }
        }
        let mut g2 = vec![0u64; k * k];
        for i in 0..k {
            for t in 0..k {
                let a = g[i * k + t];
                if a != 0 {
                    for j in 0..k {
                        g2[i * k + j] += a * g[t * k + j];
                    }
                }
            }
        }
        if g[0] == 0 || g2[0] % g[0] != 0 {
            return None;
        }
        let c = g2[0] / g[0];
        if (0..k * k).any(|t| g2[t] != c * g[t]) {
            return None;
        }
        let trace: u64 = (0..k).map(|i| g[i * k + i]).sum();
        if trace % c != 0 {
            return None;
        }
        let (mut rank, mut power) = (trace / c, 0usize);
        while rank > 1 && rank % 3 == 0 {
            rank /= 3;
            power += 1;
        }
        if rank != 1 || power != toric.entropy_trits(region) {
            return None;
        }
        agree += 1;
    }
    Some((orbit.len(), agree))
}

fn join(v: &[usize]) -> String {
    v.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}

/// Deterministic receipt (HBP rows, json=0).
pub fn receipt() -> String {
    let mut rows = Vec::new();
    let lat = Lattice::new(8).expect("L = 8 is in range");
    let toric = Css::toric(&lat);
    let electric = Css::electric(&lat);
    let pixels = Css::pixels(&lat);
    rows.push(format!(
        "LATTICE|group=Z3|L=8|links={}|star_generators={}|z_generators={}|pure={}|commutation={}|json=0",
        lat.n,
        f3_rank(&toric.x),
        f3_rank(&toric.z),
        u8::from(toric.is_pure()),
        u8::from(lat.commutation())
    ));
    let moves = gauge_move_checks::<128>(&lat);
    rows.push(match moves {
        Some((m, h, c)) => format!(
            "TRITBIT_GAUGE_MOVE|step_never_stays_and_inverts={m}|jump_hold_forward_reverse=distinct|global_hold_identity={h}|omega_stream={c}|omega_equals_direct=1|reversed_history_same_endpoint=1|verdict=MEASURED_PASS|json=0"
        ),
        None => "TRITBIT_GAUGE_MOVE|verdict=MEASURED_FAIL|json=0".to_string(),
    });
    for (name, st) in [("deconfined", &toric), ("confined", &electric), ("pixels", &pixels)] {
        rows.push(format!(
            "STATE|name={name}|pure={}|gauss_law={}|json=0",
            u8::from(st.is_pure()),
            u8::from(st.gauss_law(&lat))
        ));
    }
    for r in [3i64, 2] {
        let reg = kp_regions(&lat, r);
        let u = kp_unions(&reg);
        let sizes: Vec<usize> = reg.iter().map(|m| m.iter().filter(|&&b| b).count()).collect();
        let (s, t) = topological_trits(&toric, &reg);
        let cuts: Vec<usize> = u.iter().map(|m| lat.cut_stars(m)).collect();
        let law = s.iter().zip(&cuts).all(|(&e, &c)| e + 1 == c);
        rows.push(format!(
            "KP_DISK|R={r}|sizes={}|S_trits_deconfined={}|cut_stars={}|S=cut_stars-1={}|S_topo_trits={t}|json=0",
            join(&sizes),
            join(&s),
            join(&cuts),
            u8::from(law)
        ));
        rows.push(format!(
            "KP_CONTROLS|R={r}|S_topo_confined={}|S_topo_pixels={}|json=0",
            topological_trits(&electric, &reg).1,
            topological_trits(&pixels, &reg).1
        ));
    }
    let disk = kp_unions(&kp_regions(&lat, 3))[6].clone();
    let mut strip = vec![false; lat.n];
    for x in 0..lat.l {
        strip[2 * x] = true;
    }
    rows.push(format!(
        "LOCALITY|disk_loop_content={}|row_strip_loop_content={}|json=0",
        loop_content(&lat, &disk),
        loop_content(&lat, &strip)
    ));
    let lat2 = Lattice::new(2).expect("range");
    let all2: Vec<Vec<bool>> = (1u32..256).map(|m| (0..8).map(|i| m >> i & 1 == 1).collect()).collect();
    let lat3 = Lattice::new(3).expect("range");
    let mut regions3: Vec<Vec<bool>> = (1..=6usize).map(|k| (0..18).map(|i| i < k).collect()).collect();
    regions3.push(lat3.stars[4].iter().map(|&c| c != 0).collect());
    regions3.push(lat3.plaqs[4].iter().map(|&c| c != 0).collect());
    let fmt = |b: Option<(usize, usize)>| match b {
        Some((o, c)) => format!("orbit={o}|regions_agree={c}|verdict=MEASURED_PASS"),
        None => "verdict=MEASURED_FAIL".to_string(),
    };
    rows.push(format!("BRUTE_FORCE|L=2|{}|json=0", fmt(brute_force::<8>(&lat2, &all2))));
    rows.push(format!("BRUTE_FORCE|L=3|{}|json=0", fmt(brute_force::<18>(&lat3, &regions3))));
    rows.push(
        "MEANING|hidden_bond=1_trit=log2(3)_bits|one_bit_code_covers_forward_and_reverse|the_bond_also_averages_hold|json=0"
            .to_string(),
    );
    rows.push(
        "BOUNDARY|gauge_group=Z3_toy|limits=zero_and_infinite_electric_coupling|intermediate_coupling=NOT_TESTED|SU2_or_SU3=NOT_TESTED|continuum_mass_gap=OPEN|float_used=0|json=0"
            .to_string(),
    );
    rows.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lattice_purity_and_commutation() {
        let lat = Lattice::new(8).unwrap();
        let t = Css::toric(&lat);
        assert_eq!((lat.n, f3_rank(&t.x), f3_rank(&t.z)), (128, 63, 65));
        assert!(t.is_pure() && t.gauss_law(&lat) && lat.commutation());
        assert!(Lattice::new(1).is_none() && Lattice::new(9).is_none());
    }

    #[test]
    fn one_trit_survives_only_in_the_deconfined_vacuum() {
        let lat = Lattice::new(8).unwrap();
        let reg = kp_regions(&lat, 3);
        let (s, t) = topological_trits(&Css::toric(&lat), &reg);
        assert_eq!(s, [10, 9, 9, 15, 14, 15, 15]);
        assert_eq!(t, -1);
        assert_eq!(topological_trits(&Css::electric(&lat), &reg).1, 0);
        assert_eq!(topological_trits(&Css::pixels(&lat), &reg).1, 0);
        assert!(Css::electric(&lat).gauss_law(&lat));
        assert!(!Css::pixels(&lat).gauss_law(&lat));
    }

    #[test]
    fn tritbit_gauge_move_and_global_hold() {
        let lat = Lattice::new(2).unwrap();
        assert_eq!(gauge_move_checks::<8>(&lat), Some((8, 2, 600)));
        let lat3 = Lattice::new(3).unwrap();
        assert!(gauge_move_checks::<8>(&lat3).is_none());
    }

    #[test]
    fn brute_force_l2_exhaustive() {
        let lat = Lattice::new(2).unwrap();
        let all: Vec<Vec<bool>> = (1u32..256).map(|m| (0..8).map(|i| m >> i & 1 == 1).collect()).collect();
        assert_eq!(brute_force::<8>(&lat, &all), Some((27, 255)));
    }

    #[test]
    fn tampered_generators_and_stars_are_detected() {
        let lat = Lattice::new(4).unwrap();
        let mut t = Css::toric(&lat);
        t.z.pop();
        assert!(!t.is_pure());
        let mut bad = Lattice::new(4).unwrap();
        bad.stars[0][0] = (bad.stars[0][0] + 1) % 3;
        assert!(!bad.commutation());
    }
}
