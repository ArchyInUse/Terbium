SECTION "adc_from_hl_memory", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld hl, $C000
    ld [hl], $10
    ld a, $20
    adc a, [hl]
