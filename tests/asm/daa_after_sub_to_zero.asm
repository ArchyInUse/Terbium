SECTION "daa_after_sub_to_zero", ROM0[$0000]

    ld a, $25
    ld b, $25
    sub a, b
    daa
