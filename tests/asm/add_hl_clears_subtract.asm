SECTION "add_hl_clears_subtract", ROM0[$0000]

    ld a, $05
    ld b, $01
    sub a, b
    ld hl, $0001
    ld bc, $0001
    add hl, bc
