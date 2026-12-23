SECTION "add_hl_carry_from_bit_15", ROM0[$0000]

    ld hl, $F000
    ld bc, $1000
    add hl, bc
