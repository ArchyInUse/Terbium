SECTION "inc_overflow_keeps_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld c, $FF
    inc c
