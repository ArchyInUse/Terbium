SECTION "add_overflow_sets_zero_half_carry_and_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
