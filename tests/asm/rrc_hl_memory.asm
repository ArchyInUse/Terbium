SECTION "rrc_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $01
    rrc [hl]
