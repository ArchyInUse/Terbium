SECTION "Test", ROM0[$0000]

    LD SP, $D000
    LD A, 5
    CALL increment
    JR done

increment:
    INC A
    RET

done:
    NOP