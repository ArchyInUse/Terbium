SECTION "ld_hl_stores_its_own_low_byte", ROM0[$0000]

    ld hl, $C034
    ld [hl], l
    ld b, [hl]
