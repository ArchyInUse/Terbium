SECTION "logic_on_hl_memory", ROM0[$0000]

    ld hl, $C000
    ld [hl], $0F
    ld a, $FF
    and a, [hl]
    xor a, [hl]
    or a, [hl]
