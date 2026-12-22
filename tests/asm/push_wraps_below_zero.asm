SECTION "push_wraps_below_zero", ROM0[$0000]

    ld sp, $0000
    ld bc, $ABCD
    push bc
    pop de
