# Builds doomref: upstream doomgeneric (ref/doomgeneric, unmodified) plus
# the headless harness (ref/harness/harness.c) instead of a screen frontend.
#   make -C ref/harness OUT=/some/dir     -> /some/dir/doomref
# The flags are part of the reference: -fwrapv makes signed overflow wrap,
# which is what the Rust port must reproduce with wrapping arithmetic.

CC      ?= gcc
OUT     ?= build
SRCDIR  := ../doomgeneric/doomgeneric
CFLAGS  := -O2 -fwrapv -fno-strict-aliasing -g0 -w \
           -DNORMALUNIX -DLINUX -D_DEFAULT_SOURCE -DFEATURE_SOUND \
           -I$(SRCDIR) -Istub

SRC_DOOM := dummy am_map doomdef doomstat dstrings d_event d_items d_iwad d_loop d_main d_mode d_net f_finale f_wipe g_game hu_lib hu_stuff info i_cdmus i_endoom i_joystick i_scale i_sound i_system i_timer memio m_argv m_bbox m_cheat m_config m_controls m_fixed m_menu m_misc m_random p_ceilng p_doors p_enemy p_floor p_inter p_lights p_map p_maputl p_mobj p_plats p_pspr p_setup p_sight p_spec p_switch p_telept p_tick p_user r_bsp r_data r_draw r_main r_plane r_segs r_sky r_things sha1 sounds statdump st_lib st_stuff s_sound tables v_video wi_stuff w_checksum w_file w_main w_wad w_file_stdc i_input i_video doomgeneric

# p_saveg.c and z_zone.c are compiled through wrap_*.c (see those files).
HARNESS := harness wrap_p_saveg wrap_z_zone
OBJS := $(addprefix $(OUT)/obj/,$(addsuffix .o,$(SRC_DOOM) $(HARNESS)))

all: $(OUT)/doomref

$(OUT)/doomref: $(OBJS)
	$(CC) -o $@ $(OBJS) -lm

$(OUT)/obj/%.o: $(SRCDIR)/%.c | $(OUT)/obj
	$(CC) $(CFLAGS) -c $< -o $@

$(OUT)/obj/%.o: %.c | $(OUT)/obj
	$(CC) $(CFLAGS) -c $< -o $@

$(OUT)/obj:
	mkdir -p $@

clean:
	rm -rf $(OUT)

.PHONY: all clean
