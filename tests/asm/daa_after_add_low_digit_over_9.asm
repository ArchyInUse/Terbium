SECTION "daa_after_add_low_digit_over_9", ROM0[$0000]

    ld a, $15
    ld b, $27
    add a, b
    daa
