SECTION "rlc_ignores_old_carry", ROM0[$0000]

    scf
    ld c, $01
    rlc c
