SECTION "res_to_zero_does_not_set_zero", ROM0[$0000]

    ld a, $FF
    res 0, a
    res 1, a
    res 2, a
    res 3, a
    res 4, a
    res 5, a
    res 6, a
    res 7, a
