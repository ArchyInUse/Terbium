SECTION "ld_n16_sp_stores_little_endian", ROM0[$0000]

    ld sp, $ABCD
    ld [$C000], sp
