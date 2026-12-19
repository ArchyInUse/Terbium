SECTION "add_carry_without_half_carry", ROM0[$0000]

    ld a, $F0
    ld b, $20
    add a, b
