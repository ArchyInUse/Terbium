SECTION "Test", ROM0[$0000]

    LD A, 5

countdown:
    DEC A
    JR NZ, countdown