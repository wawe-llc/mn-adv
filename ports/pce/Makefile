.PHONY: all clean

CL65 ?= cl65
BANKS_S := ../../build/pce/banks.s
META_H  := ../../build/pce/pce_meta.h

SRCS := \
	src/crt0.s \
	src/pce_bank.s \
	src/story.c \
	src/audio.c \
	src/render.c \
	src/main.c \
	$(BANKS_S)

all: mnadv-pce.pce

mnadv-pce.pce: $(SRCS)
	@test -f $(META_H) || (echo "Run python3 ports/pce/tools/pack_pce.py first" && exit 1)
	$(CL65) -t pce -O -I src -I ../../build/pce -C pce_256k.cfg $(SRCS) -o $@

clean:
	@rm -f mnadv-pce.pce mnadv-pce.map src/*.o ../../build/pce/*.o
