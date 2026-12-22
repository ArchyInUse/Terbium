SECTION "sub_from_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $01
    ld a, $10
    sub a, [hl]
