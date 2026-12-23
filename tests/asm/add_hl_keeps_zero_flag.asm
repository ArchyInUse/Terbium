SECTION "add_hl_keeps_zero_flag", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    ld hl, $0001
    ld bc, $0001
    add hl, bc
