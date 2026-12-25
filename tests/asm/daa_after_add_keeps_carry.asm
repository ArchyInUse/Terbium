SECTION "daa_after_add_keeps_carry", ROM0[$0000]

    ld a, $90
    ld b, $70
    add a, b
    daa
