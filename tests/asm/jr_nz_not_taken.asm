SECTION "jr_nz_not_taken", ROM0[$0000]

    xor a, a
    jr nz, skip
    ld b, $11
skip:
    nop
