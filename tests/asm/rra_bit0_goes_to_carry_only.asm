SECTION "rra_bit0_goes_to_carry_only", ROM0[$0000]

    ld a, $01
    or a, a
    rra
