.PHONY: all clean

SGDK_PATH ?= /sgdk

all:
	@test -f ../../build/megadrive/md_assets.h || (echo "Run python3 ports/megadrive/tools/pack_megadrive.py first" && exit 1)
	$(MAKE) -f $(SGDK_PATH)/makefile.gen

clean:
	$(MAKE) -f $(SGDK_PATH)/makefile.gen clean
	rm -rf out
