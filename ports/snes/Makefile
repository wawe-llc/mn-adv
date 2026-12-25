ifeq ($(strip $(PVSNESLIB_HOME)),)
$(error "Please set PVSNESLIB_HOME in your environment.")
endif

include ${PVSNESLIB_HOME}/devkitsnes/snes_rules

.PHONY: bitmaps all clean

export ROMNAME := mnadv-snes
CFLAGS += -I$(CURDIR)/../../build/snes -I$(CURDIR)/src

FONT_BMP := ../../build/snes/snesfont.bmp
FONT_PIC := ../../build/snes/snesfont.pic

all: bitmaps $(ROMNAME).sfc

bitmaps: $(FONT_PIC)

$(FONT_PIC): $(FONT_BMP)
	@test -f $(FONT_BMP) || (echo "Run python3 ports/snes/tools/pack_snes.py first" && exit 1)
	$(GFXCONV) -n -gs8 -po2 -pc16 -pe1 -mR! -m! -p! $<

clean: cleanBuildRes cleanRom cleanGfx
	@rm -f src/*.ps src/*.asm *.ps
