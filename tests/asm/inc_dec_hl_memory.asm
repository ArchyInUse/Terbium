SECTION "inc_dec_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $FF
    inc [hl]
    dec [hl]
