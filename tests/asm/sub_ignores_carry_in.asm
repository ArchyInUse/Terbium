SECTION "sub_ignores_carry_in", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $05
    ld c, $05
    sub a, c
