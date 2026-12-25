SECTION "rl_shifts_carry_into_bit0", ROM0[$0000]

    scf
    ld b, $05
    rl b
