SECTION "add_hl_half_carry_from_bit_11", ROM0[$0000]

    ld hl, $0FFF
    ld de, $0001
    add hl, de
