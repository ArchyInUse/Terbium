SECTION "adc_without_carry_is_add", ROM0[$0000]

    ld a, $0E
    ld c, $01
    adc a, c
