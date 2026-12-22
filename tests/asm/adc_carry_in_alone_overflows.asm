SECTION "adc_carry_in_alone_overflows", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $FF
    ld c, $00
    adc a, c
