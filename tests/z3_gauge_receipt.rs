//! The committed Z3 gauge entanglement receipt must equal a fresh computation.
#[test]
fn receipt_matches_committed_file() {
    let fresh = triadic_one_bit::z3gauge::receipt();
    assert_eq!(fresh, include_str!("../docs/Z3-GAUGE-ENTANGLEMENT-RECEIPT.hbp"));
    assert!(fresh.contains("S_topo_trits=-1"));
    assert!(fresh.contains("S_topo_confined=0|S_topo_pixels=0"));
    assert!(fresh.contains("BRUTE_FORCE|L=3|orbit=6561|regions_agree=8|verdict=MEASURED_PASS"));
    assert!(fresh.contains("continuum_mass_gap=OPEN"));
}
