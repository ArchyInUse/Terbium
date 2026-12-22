SECTION "sbc_carry_in_alone_borrows", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $00
    ld c, $00
    sbc a, c
