SECTION "ldh_c_store_and_load", ROM0[$0000]

    ld c, $85
    ld a, $37
    ldh [c], a
    ld a, $00
    ldh a, [c]
