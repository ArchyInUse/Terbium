SECTION "nested_calls", ROM0[$0000]

    ld sp, $D000
    ld a, $00
    call outer
    jr done

outer:
    inc a
    call inner
    inc a
    ret

inner:
    inc a
    ret

done:
    nop
