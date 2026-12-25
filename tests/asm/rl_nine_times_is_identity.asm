SECTION "rl_nine_times_is_identity", ROM0[$0000]

    ld e, $A5
    scf
    ccf
    rl e
    rl e
    rl e
    rl e
    rl e
    rl e
    rl e
    rl e
    rl e
