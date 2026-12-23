TARGET = mnadv_psp_demo
OBJS = src/main.o src/paths.o src/story.o src/render.o src/audio.o src/save.o

CFLAGS = -O2 -G0 -Wall -Wextra
CXXFLAGS = $(CFLAGS) -fno-exceptions -fno-rtti
ASFLAGS = $(CFLAGS)

LIBS = -lpspgu -lpspaudio

EXTRA_TARGETS = EBOOT.PBP
PSP_EBOOT_TITLE = mn-adv Demo
PSP_EBOOT_ICON = ../../build/psp/assets/ICON0.PNG
PSP_EBOOT_PIC1 = ../../build/psp/assets/PIC1.PNG

PSPSDK := $(shell psp-config --pspsdk-path)
include $(PSPSDK)/lib/build.mak
