SECTION "rr_nine_times_is_identity", ROM0[$0000]

    ld h, $A5
    scf
    ccf
    rr h
    rr h
    rr h
    rr h
    rr h
    rr h
    rr h
    rr h
    rr h
