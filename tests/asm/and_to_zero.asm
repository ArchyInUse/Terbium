SECTION "and_to_zero", ROM0[$0000]

    ld a, $F0
    ld c, $0F
    and a, c
