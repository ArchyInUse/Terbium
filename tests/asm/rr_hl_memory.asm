SECTION "rr_hl_memory", ROM0[$0000]

    scf
    ld hl, $C000
    ld [hl], $02
    rr [hl]
