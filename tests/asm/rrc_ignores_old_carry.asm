SECTION "rrc_ignores_old_carry", ROM0[$0000]

    scf
    ld d, $3C
    rrc d
