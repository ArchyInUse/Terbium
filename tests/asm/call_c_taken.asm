SECTION "call_c_taken", ROM0[$0000]

    ld sp, $D000
    ld a, $FF
    ld b, $01
    add a, b
    call c, routine
    jr done
routine:
    inc d
    ret
done:
    nop
