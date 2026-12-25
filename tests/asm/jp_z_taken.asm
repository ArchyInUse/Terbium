SECTION "jp_z_taken", ROM0[$0000]

    xor a, a
    jp z, skip
    ld b, $11
skip:
    nop
