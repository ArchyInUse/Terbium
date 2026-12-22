SECTION "adc_carry_in_alone_half_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $0F
    ld c, $00
    adc a, c
