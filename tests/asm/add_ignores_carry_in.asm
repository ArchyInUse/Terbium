SECTION "add_ignores_carry_in", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $01
    ld c, $01
    add a, c
