        .setcpu "huc6280"
        .export _pce_set_bank

; void __fastcall__ pce_set_bank(unsigned char bank);
; Maps 8 KB HuCard bank A (0..31) into MPR3 ($6000-$7FFF).
_pce_set_bank:
        tam #$08
        rts
