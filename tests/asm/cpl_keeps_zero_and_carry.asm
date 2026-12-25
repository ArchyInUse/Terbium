SECTION "cpl_keeps_zero_and_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    cpl
