SECTION "ldh_offset_edges", ROM0[$0000]

    ld a, $5A
    ldh [$FF00], a
    ld a, $A5
    ldh [$FFFF], a
