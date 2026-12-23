ifeq ($(strip $(YAUL_INSTALL_ROOT)),)
  $(error Undefined YAUL_INSTALL_ROOT (install root directory))
endif

include $(YAUL_INSTALL_ROOT)/share/build.pre.mk

SH_PROGRAM := mnadv-saturn
SH_SRCS := \
	src/main.c \
	src/cdio.c \
	src/story.c \
	src/render.c \
	src/audio.c \
	src/save.c

SH_CFLAGS += -O2 -Isrc -Wall -Wextra

IMAGE_DIRECTORY := ../../build/saturn/cd_root
AUDIO_TRACKS_DIRECTORY := ../../build/saturn/audio_tracks

IP_VERSION := V1.000
IP_RELEASE_DATE := 20261224
IP_AREAS := JTUBKAEL
IP_PERIPHERALS := JAMKST
IP_TITLE := MN-ADV DEMO
IP_MASTER_STACK_ADDR := 0x06004000
IP_SLAVE_STACK_ADDR := 0x06001E00
IP_1ST_READ_ADDR := 0x06004000
IP_1ST_READ_SIZE := 0

include $(YAUL_INSTALL_ROOT)/share/build.post.iso-cue.mk
