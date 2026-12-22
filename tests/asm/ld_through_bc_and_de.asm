SECTION "ld_through_bc_and_de", ROM0[$0000]

    ld bc, $C100
    ld de, $C101
    ld a, $AB
    ld [bc], a
    ld a, $CD
    ld [de], a
    ld a, [bc]
