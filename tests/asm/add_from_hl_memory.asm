SECTION "add_from_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $0F
    ld a, $01
    add a, [hl]
