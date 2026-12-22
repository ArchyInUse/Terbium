SECTION "pop_af_clears_low_flag_bits", ROM0[$0000]

    ld sp, $D000
    ld bc, $12FF
    push bc
    pop af
