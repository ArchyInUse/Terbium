SECTION "add_hl_sp", ROM0[$0000]

    ld sp, $0001
    ld hl, $FFFF
    add hl, sp
