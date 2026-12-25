SECTION "jp_nz_taken", ROM0[$0000]

    ld a, $01
    or a, a
    jp nz, skip
    ld b, $11
skip:
    nop
