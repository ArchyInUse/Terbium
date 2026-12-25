SECTION "sla_shifts_in_zero_ignoring_carry", ROM0[$0000]

    scf
    ld b, $C1
    sla b
