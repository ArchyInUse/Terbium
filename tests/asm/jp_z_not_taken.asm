SECTION "jp_z_not_taken", ROM0[$0000]

    ld a, $01
    or a, a
    jp z, skip
    ld b, $11
skip:
    nop
