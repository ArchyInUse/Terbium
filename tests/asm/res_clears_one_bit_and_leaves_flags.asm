SECTION "res_clears_one_bit_and_leaves_flags", ROM0[$0000]

    xor a, a
    scf
    cpl
    ld b, $FF
    res 3, b
