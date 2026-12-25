SECTION "swap_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $F0
    swap [hl]
