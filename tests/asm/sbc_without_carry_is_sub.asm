SECTION "sbc_without_carry_is_sub", ROM0[$0000]

    ld a, $05
    ld c, $03
    sbc a, c
