SECTION "sub_a_from_itself", ROM0[$0000]

    ld a, $42
    sub a, a
