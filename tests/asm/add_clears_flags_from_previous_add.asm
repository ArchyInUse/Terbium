SECTION "add_clears_flags_from_previous_add", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $01
    add a, b
