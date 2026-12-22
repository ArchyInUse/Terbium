SECTION "push_pop_every_pair_reverses_order", ROM0[$0000]

    ld sp, $D000
    ld bc, $1122
    ld de, $3344
    ld hl, $5566
    push bc
    push de
    push hl
    pop bc
    pop de
    pop hl
