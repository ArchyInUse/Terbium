SECTION "srl_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $FF
    srl [hl]
