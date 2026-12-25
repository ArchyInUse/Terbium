SECTION "rst_38_calls_and_returns", ROM0[$0000]

    ld sp, $D000
    jp start
    ds $38 - @, 0
    inc b
    ret
start:
    rst $38
    nop
