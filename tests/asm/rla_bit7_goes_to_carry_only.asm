SECTION "rla_bit7_goes_to_carry_only", ROM0[$0000]

    ld a, $80
    or a, a
    rla
