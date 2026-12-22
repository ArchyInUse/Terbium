SECTION "dec_underflow_keeps_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $00
    dec a
