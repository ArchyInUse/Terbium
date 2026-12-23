SECTION "add_hl_bc", ROM0[$0000]

    ld hl, $1234
    ld bc, $1111
    add hl, bc
