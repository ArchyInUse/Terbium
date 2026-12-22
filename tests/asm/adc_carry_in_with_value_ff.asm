SECTION "adc_carry_in_with_value_ff", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $01
    ld c, $FF
    adc a, c
