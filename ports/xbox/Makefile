XBE_TITLE = Mongolian\ Wind\ Demo
NXDK_DIR ?= /usr/src/nxdk
NXDK_SDL = y

SRCS = \
	$(CURDIR)/src/main.c \
	$(CURDIR)/src/story.c \
	$(CURDIR)/src/save.c \
	$(CURDIR)/src/audio.c \
	$(CURDIR)/src/render.c

CFLAGS += -I$(CURDIR)/src -O2 -Wno-unused-parameter

include $(NXDK_DIR)/Makefile
