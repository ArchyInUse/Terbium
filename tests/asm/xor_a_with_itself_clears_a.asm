SECTION "xor_a_with_itself_clears_a", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld a, $5A
    xor a, a
