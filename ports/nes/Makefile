.PHONY: all clean

CL65 ?= cl65
BANKS_S := ../../build/nes/banks.s
META_H  := ../../build/nes/nes_meta.h

SRCS := \
	src/ines_header.s \
	src/mmc3.c \
	src/story.c \
	src/save.c \
	src/audio.c \
	src/render.c \
	src/main.c \
	$(BANKS_S)

all: mnadv-nes.nes

mnadv-nes.nes: $(SRCS)
	@test -f $(META_H) || (echo "Run python3 ports/nes/tools/pack_nes.py first" && exit 1)
	$(CL65) -t nes -O -I src -I ../../build/nes -C nes_mmc3.cfg $(SRCS) -o $@

clean:
	@rm -f mnadv-nes.nes mnadv-nes.map src/*.o ../../build/nes/*.o
