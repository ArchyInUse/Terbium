SECTION "daa_after_add_no_adjust_needed", ROM0[$0000]

    ld a, $12
    ld b, $34
    add a, b
    daa
