SECTION "bit_keeps_carry", ROM0[$0000]

    scf
    ld c, $01
    bit 0, c
