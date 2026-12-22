SECTION "or_combines_and_clears_flags", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $F0
    ld d, $0F
    or a, d
