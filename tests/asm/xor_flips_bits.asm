SECTION "xor_flips_bits", ROM0[$0000]

    ld a, $FF
    ld c, $0F
    xor a, c
