SECTION "jp_c_taken", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    jp c, skip
    ld c, $11
skip:
    nop
