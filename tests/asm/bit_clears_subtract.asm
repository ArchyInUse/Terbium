SECTION "bit_clears_subtract", ROM0[$0000]

    sub a, a
    ld d, $FF
    bit 3, d
