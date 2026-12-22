SECTION "jr_forward_skips", ROM0[$0000]

    jr over
    ld a, $FF
over:
    ld b, $02
