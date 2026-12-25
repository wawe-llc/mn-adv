ifeq ($(strip $(DEVKITPRO)),)
$(error "Please set DEVKITPRO in your environment.")
endif

TOPDIR ?= $(CURDIR)
include $(DEVKITPRO)/wut/share/wut_rules

TARGET        := mnadv-wiiu
BUILD         := build
SOURCES       := src
INCLUDES      := src
APP_CONTENT   := $(TOPDIR)/../../build/wiiu/content
APP_NAME      := Mongolian Wind Demo
APP_SHORTNAME := Mongolian Wind
APP_AUTHOR    := WAWE LLC
APP_ICON      := $(TOPDIR)/icon.png

CFLAGS   := -g -O2 -Wall -Wextra -Wno-unused-parameter -ffunction-sections $(MACHDEP) -I$(TOPDIR)/src $(INCLUDE)
LDFLAGS  := -g $(ARCH) $(RPXSPECS) -Wl,-Map,$(notdir $*.map)
LIBS     := -lwut -lm

ifneq ($(BUILD),$(notdir $(CURDIR)))

export OUTPUT   := $(CURDIR)/$(TARGET)
export TOPDIR   := $(CURDIR)
export VPATH    := $(foreach dir,$(SOURCES),$(CURDIR)/$(dir))
export DEPSDIR  := $(CURDIR)/$(BUILD)

CFILES := $(foreach dir,$(SOURCES),$(notdir $(wildcard $(dir)/*.c)))
export OFILES   := $(CFILES:.c=.o)
export INCLUDE  := $(foreach dir,$(INCLUDES),-I$(CURDIR)/$(dir)) -I$(WUT_ROOT)/include
export LIBPATHS := -L$(WUT_ROOT)/lib

.PHONY: $(BUILD) clean all

all: $(BUILD)

$(BUILD):
	@[ -d $@ ] || mkdir -p $@
	@$(MAKE) --no-print-directory -C $(BUILD) -f $(CURDIR)/Makefile

clean:
	@rm -fr $(BUILD) $(TARGET).elf $(TARGET).rpx $(TARGET).wuhb $(TARGET).lst $(TARGET).map

else

DEPENDS := $(OFILES:.o=.d)

$(OUTPUT).wuhb: $(OUTPUT).rpx
	@wuhbtool $< $@ --content=$(APP_CONTENT) --name="$(APP_NAME)" --short-name="$(APP_SHORTNAME)" --author="$(APP_AUTHOR)" --icon=$(APP_ICON)

$(OUTPUT).rpx: $(OUTPUT).elf
	@elf2rpl $< $@

$(OUTPUT).elf: $(OFILES)
	$(CC) $(LDFLAGS) $(OFILES) $(LIBPATHS) $(LIBS) -o $@

-include $(DEPENDS)

endif
