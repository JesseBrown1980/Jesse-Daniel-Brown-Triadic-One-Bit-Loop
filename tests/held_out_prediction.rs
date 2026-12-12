use triadic_one_bit::{infer_shared_direction, step};

fn run_held_out<const N: usize>(v: [u8; N], bits: &[bool], train_len: usize) {
    assert!(train_len > 0 && train_len < bits.len());
    let mut states = Vec::with_capacity(bits.len() + 1);
    states.push(core::array::from_fn(|i| (i % 3) as u8));
    for &bit in bits {
        let next = step(*states.last().unwrap(), v, bit).unwrap();
        states.push(next);
    }

    // Only training transitions are exposed to inference.
    let training: Vec<([u8; N], [u8; N])> = (0..train_len)
        .map(|i| (states[i], states[i + 1]))
        .collect();
    let (inferred, _) = infer_shared_direction(&training).unwrap();

    // The first training bit fixes the arbitrary canonical sign of inferred.
    // Held-out command bits are converted to that sign convention.
    let first_bit = bits[0];
    for i in train_len..bits.len() {
        let canonical_bit = bits[i] == first_bit;
        let predicted = step(states[i], inferred, canonical_bit).unwrap();
        assert_eq!(predicted, states[i + 1], "held-out transition {i}");
    }
}

#[test]
fn predicts_held_out_60d_transitions_without_training_leakage() {
    let v = core::array::from_fn::<_, 60, _>(|i| ((i + 1) % 3) as u8);
    let bits = [
        true, false, true, true, false, false, true, false,
        true, true, false, true, false, false, true, true,
    ];
    run_held_out(v, &bits, 5);
}

#[test]
fn predicts_when_training_selects_the_inverse_canonical_orientation() {
    let v = core::array::from_fn::<_, 3, _>(|i| [1u8, 2, 1][i]);
    let bits = [false, true, false, false, true, true, false, true];
    run_held_out(v, &bits, 3);
}

#[test]
fn held_out_transition_from_a_different_direction_is_rejected_by_prediction() {
    let v = [1u8, 2, 1];
    let bits = [true, false, true, false, true];
    let mut states = vec![[0u8, 1, 2]];
    for &bit in &bits {
        states.push(step(*states.last().unwrap(), v, bit).unwrap());
    }
    let training = [
        (states[0], states[1]),
        (states[1], states[2]),
        (states[2], states[3]),
    ];
    let (inferred, _) = infer_shared_direction(&training).unwrap();

    // Corrupt one held-out coordinate so it no longer follows the learned vector.
    let mut altered = states[4];
    altered[0] = (altered[0] + 1) % 3;
    let predicted = step(states[3], inferred, bits[3] == bits[0]).unwrap();
    assert_ne!(predicted, altered);
}
