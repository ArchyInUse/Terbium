SECTION "sbc_n8_with_carry", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $10
    sbc a, $0F
