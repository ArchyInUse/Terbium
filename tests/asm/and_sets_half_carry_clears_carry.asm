SECTION "and_sets_half_carry_clears_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $F0
    ld c, $3C
    and a, c
