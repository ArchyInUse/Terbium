SECTION "jp_hl", ROM0[$0000]

    ld hl, target
    jp hl
    ld b, $11
target:
    nop
