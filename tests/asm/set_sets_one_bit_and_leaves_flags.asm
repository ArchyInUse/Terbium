SECTION "set_sets_one_bit_and_leaves_flags", ROM0[$0000]

    xor a, a
    scf
    cpl
    ld b, $00
    set 5, b
