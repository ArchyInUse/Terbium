SECTION "daa_after_add_half_carry", ROM0[$0000]

    ld a, $09
    ld b, $09
    add a, b
    daa
