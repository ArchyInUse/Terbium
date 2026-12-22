SECTION "jr_z_taken", ROM0[$0000]

    xor a, a
    jr z, skip
    ld b, $11
skip:
    nop
