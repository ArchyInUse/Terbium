SECTION "daa_after_add_high_digit_over_9", ROM0[$0000]

    ld a, $90
    ld b, $20
    add a, b
    daa
