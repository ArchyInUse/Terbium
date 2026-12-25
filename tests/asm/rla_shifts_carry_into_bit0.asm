SECTION "rla_shifts_carry_into_bit0", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $05
    rla
