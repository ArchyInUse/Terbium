SECTION "daa_after_sub_half_borrow", ROM0[$0000]

    ld a, $42
    ld b, $15
    sub a, b
    daa
