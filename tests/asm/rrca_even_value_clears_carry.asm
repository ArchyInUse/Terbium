SECTION "rrca_even_value_clears_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $3C
    rrca
