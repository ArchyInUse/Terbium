SECTION "ld_through_hl", ROM0[$0000]

    LD HL, $C000
    LD B, $12
    LD [HL], B
    LD C, [HL]
    LD A, C
