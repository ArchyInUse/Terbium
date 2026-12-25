SECTION "jp_nc_taken", ROM0[$0000]

    ld a, $01
    or a, a
    jp nc, skip
    ld b, $11
skip:
    nop
