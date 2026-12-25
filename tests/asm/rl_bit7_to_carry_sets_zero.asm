SECTION "rl_bit7_to_carry_sets_zero", ROM0[$0000]

    scf
    ccf
    ld c, $80
    rl c
