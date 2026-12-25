SECTION "daa_after_sub_keeps_carry", ROM0[$0000]

    ld a, $10
    ld b, $20
    sub a, b
    daa
