SECTION "rlca_clears_half_carry", ROM0[$0000]

    ld a, $40
    and a, a
    rlca
