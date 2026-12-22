SECTION "sbc_carry_in_makes_zero", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $10
    ld c, $0F
    sbc a, c
