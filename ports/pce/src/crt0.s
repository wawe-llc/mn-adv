; Custom HuC6280 startup for 256 KB banked HuCard (MPR7=Bank 0, MPR4..6=Banks 1..3, MPR3=Bank 4..31).
        .setcpu "huc6280"
        .export __STARTUP__ : absolute = 1
        .export _exit, initmainargs

        .import _main, initlib, donelib, push0
        .import IRQStub, __nmi
        .import __MAIN_START__, __MAIN_SIZE__
        .import __DATA_LOAD__, __DATA_RUN__, __DATA_SIZE__
        .import __BSS_RUN__, __BSS_SIZE__
        .importzp sp

        .include "pce.inc"

.segment "STARTUP"
reset:
        sei
        cld
        csh
        ldx #$FF
        txs

        ; Map hardware I/O (MPR0), work RAM (MPR1), fixed code banks 1..3 (MPR4..6), data bank 4 (MPR3)
        lda #$FF
        tam #$01
        lda #$F8
        tam #$02
        lda #$01
        tam #$10
        lda #$02
        tam #$20
        lda #$03
        tam #$40
        lda #$04
        tam #$08

        ; Disable timer, enable VDC IRQ1 only
        stz TIMER_CTRL
        lda #$05
        sta IRQ_MASK

        ; Clear BSS byte-by-byte (safe for any size including 0)
        lda #<__BSS_RUN__
        sta $20F0
        lda #>__BSS_RUN__
        sta $20F1
        lda #<__BSS_SIZE__
        sta $20F2
        lda #>__BSS_SIZE__
        sta $20F3
        ldy #$00
@bss_loop:
        lda $20F2
        ora $20F3
        beq @bss_done
        lda #$00
        sta ($F0),y
        inc $20F0
        bne :+
        inc $20F1
:       lda $20F2
        bne :+
        dec $20F3
:       dec $20F2
        bra @bss_loop
@bss_done:

        ; Copy DATA from ROM (__DATA_LOAD__) to RAM (__DATA_RUN__)
        lda #<__DATA_LOAD__
        sta $20F0
        lda #>__DATA_LOAD__
        sta $20F1
        lda #<__DATA_RUN__
        sta $20F4
        lda #>__DATA_RUN__
        sta $20F5
        lda #<__DATA_SIZE__
        sta $20F2
        lda #>__DATA_SIZE__
        sta $20F3
@data_loop:
        lda $20F2
        ora $20F3
        beq @data_done
        lda ($F0),y
        sta ($F4),y
        inc $20F0
        bne :+
        inc $20F1
:       inc $20F4
        bne :+
        inc $20F5
:       lda $20F2
        bne :+
        dec $20F3
:       dec $20F2
        bra @data_loop
@data_done:

        ; Set cc65 C parameter stack pointer
        lda #<(__MAIN_START__ + __MAIN_SIZE__)
        sta sp
        lda #>(__MAIN_START__ + __MAIN_SIZE__)
        sta sp+1

        jsr initlib
        jsr push0
        jsr _main
_exit:
        jsr donelib
@halt:  bra @halt

initmainargs:
        rts

.segment "VECTORS"
        .word IRQStub   ; $FFF6 IRQ2 / BRK
        .word IRQStub   ; $FFF8 IRQ1 (VDC)
        .word IRQStub   ; $FFFA Timer
        .word __nmi     ; $FFFC NMI
        .word reset     ; $FFFE RESET
