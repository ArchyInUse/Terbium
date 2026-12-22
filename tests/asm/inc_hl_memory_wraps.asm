SECTION "inc_hl_memory_wraps", ROM0[$0000]

    ld hl, $C000
    ld [hl], $FF
    inc [hl]
