SECTION "jr_z_not_taken", ROM0[$0000]

    ld a, $01
    or a, a
    jr z, skip
    ld b, $11
skip:
    nop
