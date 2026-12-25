.PHONY: all clean

CL65 ?= cl65
BUILD_DIR := ../../build/apple2
SRCS := src/hgr_seg.s src/main.c src/story.c src/save.c src/audio.c src/render.c

all: mnadv-apple2.bin

mnadv-apple2.bin: $(SRCS) $(BUILD_DIR)/apple2_qr.h
	$(CL65) -t apple2enh -O -C apple2enh-hgr.cfg -I src -I $(BUILD_DIR) $(SRCS) -o mnadv-apple2.bin

clean:
	rm -f mnadv-apple2.bin src/*.o *.o
