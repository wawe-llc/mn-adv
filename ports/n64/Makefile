BUILD_DIR = ../../build/n64/obj
SOURCE_DIR = src
LIBDRAGON_PREVIEW = 2

N64_MKDFS_ROOT = ../../build/n64/dfs
N64_ROM_TITLE = "MN-ADV DEMO"
N64_ROM_SAVETYPE = sram256k
N64_ROM_EXPANSIONPAK = unused
N64_ROM_REGIONFREE = 1

include $(N64_INST)/include/n64.mk

OBJS = \
	$(BUILD_DIR)/main.o \
	$(BUILD_DIR)/story.o \
	$(BUILD_DIR)/save.o \
	$(BUILD_DIR)/audio.o \
	$(BUILD_DIR)/render.o

all: mnadv-n64-demo.z64
	@mkdir -p ../../build/n64/dist
	cp -f mnadv-n64-demo.z64 ../../build/n64/dist/mnadv-n64-demo.z64

$(BUILD_DIR)/mnadv-n64-demo.dfs: $(wildcard $(N64_MKDFS_ROOT)/* $(N64_MKDFS_ROOT)/*/*)
$(BUILD_DIR)/mnadv-n64-demo.elf: $(OBJS)
mnadv-n64-demo.z64: $(BUILD_DIR)/mnadv-n64-demo.dfs

clean:
	rm -rf $(BUILD_DIR) mnadv-n64-demo.z64 ../../build/n64/dist/mnadv-n64-demo.z64

.PHONY: all clean
-include $(wildcard $(BUILD_DIR)/*.d)
