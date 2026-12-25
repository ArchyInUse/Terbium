SECTION "rr_bit0_to_carry_sets_zero", ROM0[$0000]

    scf
    ccf
    ld e, $01
    rr e
