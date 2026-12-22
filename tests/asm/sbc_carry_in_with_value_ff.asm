SECTION "sbc_carry_in_with_value_ff", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $FF
    ld c, $FF
    sbc a, c
