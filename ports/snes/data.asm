.include "hdr.asm"

.section ".rodata_font" superfree
snesfont:
.incbin "../../build/snes/snesfont.pic"
.ends

.include "../../build/snes/bg_banks.asm"
.include "../../build/snes/story_banks.asm"
