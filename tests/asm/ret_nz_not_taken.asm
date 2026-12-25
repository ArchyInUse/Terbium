SECTION "ret_nz_not_taken", ROM0[$0000]

    ld sp, $D000
    call routine
    jr done
routine:
    xor a, a
    ret nz
    ld c, $11
    ret
done:
    nop
