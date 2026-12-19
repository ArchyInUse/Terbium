SECTION "load_add_and_store", ROM0[$0000]

    ld a, $05
    ld b, $03
    add a, b
    ld [$C000], a
    nop
