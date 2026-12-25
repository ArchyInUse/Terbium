SECTION "bit_hl_memory_costs_12", ROM0[$0000]

    ld hl, $C000
    ld [hl], $04
    bit 1, [hl]
