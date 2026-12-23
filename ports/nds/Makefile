# SPDX-License-Identifier: CC0-1.0
export WONDERFUL_TOOLCHAIN ?= /opt/wonderful
export BLOCKSDS ?= $(WONDERFUL_TOOLCHAIN)/thirdparty/blocksds/core

NAME		:= mnadv-nds-demo
GAME_TITLE	:= mn-adv Demo
GAME_SUBTITLE	:= mn-adv Demo (Ch.1-2)
GAME_AUTHOR	:= mn-adv Demo
GAME_ICON	:= icon.gif

SOURCEDIRS	:= source
INCLUDEDIRS	:= source
NITROFSDIR	:= ../../build/nds/nitrofiles

DEFINES		:=
ARM7ELF		:= $(BLOCKSDS)/sys/arm7/main_core/arm7_maxmod.elf
LIBS		:= -lmm9 -lnds9
LIBDIRS		:= $(BLOCKSDS)/libs/maxmod $(BLOCKSDS)/libs/libnds

BUILDDIR	:= ../../build/nds/obj
ELF		:= ../../build/nds/obj/$(NAME).elf
DUMP		:= ../../build/nds/obj/$(NAME).dump
MAP		:= ../../build/nds/obj/$(NAME).map
ROM		:= ../../build/nds/dist/$(NAME).nds

include $(BLOCKSDS)/sys/default_makefiles/rom_arm9/Makefile
