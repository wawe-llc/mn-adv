.PHONY: all crt clean

CL65 ?= cl65
PYTHON ?= python3
BUILD_DIR := ../../build/c64
SRCS := src/main.c src/story.c src/audio.c src/render.c

all: mnadv-c64.prg

mnadv-c64.prg: $(SRCS) $(BUILD_DIR)/c64_meta.h
	$(CL65) -t c64 -O -I src -I $(BUILD_DIR) -Wl -D__HIMEM__=\$$8000 $(SRCS) -o mnadv-c64.prg

crt: mnadv-c64.prg
	$(PYTHON) tools/pack_c64.py --mkcrt mnadv-c64.prg mnadv-c64.crt

clean:
	rm -f mnadv-c64.prg mnadv-c64.crt src/*.o *.o
