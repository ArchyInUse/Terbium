SECTION "set_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $00
    set 0, [hl]
