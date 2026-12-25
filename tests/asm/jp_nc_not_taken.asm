SECTION "jp_nc_not_taken", ROM0[$0000]

    ld a, $FF
    ld b, $01
    add a, b
    jp nc, skip
    ld c, $11
skip:
    nop
