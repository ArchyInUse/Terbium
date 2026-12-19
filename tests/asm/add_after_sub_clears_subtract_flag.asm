SECTION "add_after_sub_clears_subtract_flag", ROM0[$0000]

    ld a, $05
    ld b, $05
    sub a, b
    ld a, $01
    add a, b
