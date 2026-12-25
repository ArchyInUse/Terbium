SECTION "daa_after_add_wraps_to_zero", ROM0[$0000]

    ld a, $99
    ld b, $01
    add a, b
    daa
