SECTION "all_four_flags_at_once", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld b, $FF
    sbc a, b
