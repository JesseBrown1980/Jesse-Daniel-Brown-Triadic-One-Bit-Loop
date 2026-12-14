# HyperBEHCS embedding v1

Source: https://github.com/JesseBrown1980/dbbh-coms-quant-prism/blob/main/src/lib.rs (reviewed blob c33a89d15c946920a82aae160c09936d7ac98231). HYPERBEHCS_DIM=60, selector [u16;60], each coordinate a 10-bit glyph, derive_selector SHA256-derived. Quant wiring source blob 365345ff07200e8a1b20aa59e06f4263b2a61426 identifies routing metadata separately from authoritative body.

Seven base-three digits per glyph give an injective embedding into F3^420. Reject decoded glyphs >=1024. The full embedded state occupies 84 bytes in five-trit groups, versus 75 bytes for original packed 10-bit glyphs. No compression gain claimed. Additive differences between observed embedded endpoints telescope, but arbitrary translations need not preserve the valid glyph subset. SHA-derived selector generation is not established to be additive or predictable. Synthetic endpoint bridge tests are not original room replay. Original source fixture acquisition and native SHA inheritance remain next gates.

Omega60 receipt run 49318891712 passed; new embedding tests pending CI.
