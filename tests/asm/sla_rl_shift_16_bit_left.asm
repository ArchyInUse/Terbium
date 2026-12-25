SECTION "sla_rl_shift_16_bit_left", ROM0[$0000]

    ld bc, $4080
    sla c
    rl b
