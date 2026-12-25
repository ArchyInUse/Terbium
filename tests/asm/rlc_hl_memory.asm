SECTION "rlc_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $80
    rlc [hl]
