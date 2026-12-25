SECTION "res_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $FF
    res 7, [hl]
