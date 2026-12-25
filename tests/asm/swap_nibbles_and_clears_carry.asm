SECTION "swap_nibbles_and_clears_carry", ROM0[$0000]

    scf
    ld b, $12
    swap b
