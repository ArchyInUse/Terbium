SECTION "rl_hl_memory", ROM0[$0000]

    scf
    ld hl, $C000
    ld [hl], $40
    rl [hl]
