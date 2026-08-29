#!/usr/bin/env python3
import struct
import json
import glob
import sys

def subset_ttf(src_path, dst_path, keep_chars):
    with open(src_path, "rb") as f:
        data = f.read()

    # Parse SFNT Header
    num_tables = struct.unpack_from(">H", data, 4)[0]
    tables = {}
    for i in range(num_tables):
        off = 12 + i * 16
        tag = data[off:off+4]
        chk, toff, tlen = struct.unpack_from(">III", data, off+4)
        tables[tag] = (toff, tlen)

    # 1. Parse 'head'
    head_off, _ = tables[b'head']
    index_to_loc_fmt = struct.unpack_from(">h", data, head_off + 50)[0]

    # 2. Parse 'maxp'
    maxp_off, _ = tables[b'maxp']
    num_glyphs = struct.unpack_from(">H", data, maxp_off + 4)[0]

    # 3. Parse 'loca' & 'glyf'
    loca_off, _ = tables[b'loca']
    glyf_off, _ = tables[b'glyf']

    glyph_offsets = []
    if index_to_loc_fmt == 0:
        for i in range(num_glyphs + 1):
            val = struct.unpack_from(">H", data, loca_off + i * 2)[0] * 2
            glyph_offsets.append(val)
    else:
        for i in range(num_glyphs + 1):
            val = struct.unpack_from(">I", data, loca_off + i * 4)[0]
            glyph_offsets.append(val)

    # 4. Parse 'cmap' format 4
    cmap_off, _ = tables[b'cmap']
    num_subtables = struct.unpack_from(">H", data, cmap_off + 2)[0]
    subtable_off = None
    for i in range(num_subtables):
        plat, enc, off = struct.unpack_from(">HHI", data, cmap_off + 4 + i * 8)
        fmt = struct.unpack_from(">H", data, cmap_off + off)[0]
        if fmt == 4:
            subtable_off = cmap_off + off
            break

    if not subtable_off:
        raise RuntimeError("No format 4 cmap subtable found")

    seg_count = struct.unpack_from(">H", data, subtable_off + 6)[0] // 2
    end_codes_off = subtable_off + 14
    start_codes_off = end_codes_off + seg_count * 2 + 2
    id_delta_off = start_codes_off + seg_count * 2
    id_range_off = id_delta_off + seg_count * 2

    char_to_orig_gid = {}
    for s in range(seg_count):
        end_code = struct.unpack_from(">H", data, end_codes_off + s * 2)[0]
        start_code = struct.unpack_from(">H", data, start_codes_off + s * 2)[0]
        id_delta = struct.unpack_from(">h", data, id_delta_off + s * 2)[0]
        id_range = struct.unpack_from(">H", data, id_range_off + s * 2)[0]

        if start_code == 0xFFFF:
            break

        for c in range(start_code, end_code + 1):
            if id_range == 0:
                gid = (c + id_delta) & 0xFFFF
            else:
                addr = (id_range_off + s * 2) + id_range + (c - start_code) * 2
                gid = struct.unpack_from(">H", data, addr)[0]
                if gid != 0:
                    gid = (gid + id_delta) & 0xFFFF
            if gid < num_glyphs:
                char_to_orig_gid[chr(c)] = gid

    # 5. Determine required GIDs (include glyph 0 for .notdef)
    used_gids = {0}
    for c in keep_chars:
        if c in char_to_orig_gid:
            used_gids.add(char_to_orig_gid[c])

    # Parse composite glyph dependencies
    def add_composite_deps(gid):
        if gid >= num_glyphs: return
        start = glyph_offsets[gid]
        end = glyph_offsets[gid + 1]
        if start == end: return
        num_contours = struct.unpack_from(">h", data, glyf_off + start)[0]
        if num_contours < 0: # Composite glyph
            off = glyf_off + start + 10
            while True:
                flags, comp_gid = struct.unpack_from(">HH", data, off)
                if comp_gid not in used_gids:
                    used_gids.add(comp_gid)
                    add_composite_deps(comp_gid)
                off += 4
                if flags & 0x0001: off += 4 # ARG_1_AND_2_ARE_WORDS
                else: off += 2
                if flags & 0x0008: off += 2 # WE_HAVE_A_SCALE
                elif flags & 0x0040: off += 4 # WE_HAVE_AN_X_AND_Y_SCALE
                elif flags & 0x0080: off += 8 # WE_HAVE_A_TWO_BY_TWO
                if not (flags & 0x0020): # MORE_COMPONENTS
                    break

    for g in list(used_gids):
        add_composite_deps(g)

    # Sort old GIDs and build mapping old_gid -> new_gid
    sorted_orig_gids = sorted(used_gids)
    orig_to_new_gid = {old: new for new, old in enumerate(sorted_orig_gids)}
    new_num_glyphs = len(sorted_orig_gids)

    # 6. Build new 'glyf' and 'loca'
    new_glyf = bytearray()
    new_loca = []
    for old_gid in sorted_orig_gids:
        start = glyph_offsets[old_gid]
        end = glyph_offsets[old_gid + 1]
        gdata = data[glyf_off + start : glyf_off + end]
        if gdata and struct.unpack_from(">h", gdata, 0)[0] < 0:
            # Remap component GIDs in composite glyph
            gdata_mut = bytearray(gdata)
            off = 10
            while True:
                flags, comp_gid = struct.unpack_from(">HH", gdata_mut, off)
                new_comp_gid = orig_to_new_gid.get(comp_gid, 0)
                struct.pack_into(">H", gdata_mut, off + 2, new_comp_gid)
                off += 4
                if flags & 0x0001: off += 4
                else: off += 2
                if flags & 0x0008: off += 2
                elif flags & 0x0040: off += 4
                elif flags & 0x0080: off += 8
                if not (flags & 0x0020): break
            gdata = bytes(gdata_mut)

        # Pad to 2-byte alignment
        if len(gdata) % 2 != 0:
            gdata += b'\x00'

        new_loca.append(len(new_glyf))
        new_glyf.extend(gdata)
    new_loca.append(len(new_glyf))

    # Pad glyf to 4-byte alignment
    while len(new_glyf) % 4 != 0:
        new_glyf.append(0)

    # Build new loca bytes (using 32-bit format)
    new_loca_bytes = struct.pack(f">{len(new_loca)}I", *new_loca)

    # 7. Update 'head' (set indexToLocFormat to 1)
    head_data = bytearray(data[head_off : head_off + 54])
    struct.pack_into(">h", head_data, 50, 1) # 32-bit loca
    struct.pack_into(">I", head_data, 8, 0) # Clear checkSumAdjustment

    # 8. Update 'maxp'
    maxp_data = bytearray(data[maxp_off : maxp_off + 32])
    struct.pack_into(">H", maxp_data, 4, new_num_glyphs)

    # 9. Update 'hmtx' & 'hhea'
    hhea_off, _ = tables[b'hhea']
    hmtx_off, _ = tables[b'hmtx']
    orig_num_hmetrics = struct.unpack_from(">H", data, hhea_off + 34)[0]

    def get_orig_hmetric(gid):
        if gid < orig_num_hmetrics:
            adv, lsb = struct.unpack_from(">Hh", data, hmtx_off + gid * 4)
        else:
            adv = struct.unpack_from(">H", data, hmtx_off + (orig_num_hmetrics - 1) * 4)[0]
            lsb = struct.unpack_from(">h", data, hmtx_off + orig_num_hmetrics * 4 + (gid - orig_num_hmetrics) * 2)[0]
        return adv, lsb

    new_hmtx = bytearray()
    for old_gid in sorted_orig_gids:
        adv, lsb = get_orig_hmetric(old_gid)
        new_hmtx.extend(struct.pack(">Hh", adv, lsb))

    new_hhea = bytearray(data[hhea_off : hhea_off + 36])
    struct.pack_into(">H", new_hhea, 34, new_num_glyphs)

    # 10. Build new 'cmap' (Format 4)
    # Collect all supported char -> new_gid
    char_map = []
    for c, old_gid in char_to_orig_gid.items():
        if old_gid in orig_to_new_gid:
            char_map.append((ord(c), orig_to_new_gid[old_gid]))
    char_map.sort()

    # Build segments
    segments = []
    if char_map:
        cur_start = char_map[0][0]
        cur_end = cur_start
        cur_delta = (char_map[0][1] - cur_start) & 0xFFFF
        is_contiguous = True

        for cp, gid in char_map[1:]:
            delta = (gid - cp) & 0xFFFF
            if cp == cur_end + 1 and delta == cur_delta:
                cur_end = cp
            else:
                segments.append((cur_start, cur_end, cur_delta))
                cur_start = cp
                cur_end = cp
                cur_delta = delta
        segments.append((cur_start, cur_end, cur_delta))
    # Final segment 0xFFFF
    segments.append((0xFFFF, 0xFFFF, 1))

    seg_count_new = len(segments)
    search_range = 2 * (1 << (seg_count_new.bit_length() - 1))
    entry_selector = (seg_count_new.bit_length() - 1)
    range_shift = 2 * seg_count_new - search_range

    cmap_sub4 = bytearray()
    cmap_sub4.extend(struct.pack(">HHHHHH", 4, 0, 0, seg_count_new * 2, search_range, entry_selector))
    cmap_sub4.extend(struct.pack(">H", range_shift))

    # endCode[segCount]
    for _, end_c, _ in segments:
        cmap_sub4.extend(struct.pack(">H", end_c))
    cmap_sub4.extend(b"\x00\x00") # reservedPad
    # startCode[segCount]
    for start_c, _, _ in segments:
        cmap_sub4.extend(struct.pack(">H", start_c))
    # idDelta[segCount]
    for _, _, delta in segments:
        cmap_sub4.extend(struct.pack(">h", (delta if delta < 0x8000 else delta - 0x10000)))
    # idRangeOffset[segCount] (all 0 since deltas handle contiguous ranges)
    cmap_sub4.extend(b"\x00\x00" * seg_count_new)

    struct.pack_into(">H", cmap_sub4, 2, len(cmap_sub4)) # subtable length

    # Wrap cmap table header
    new_cmap = bytearray()
    new_cmap.extend(struct.pack(">HH", 0, 1)) # version=0, numTables=1
    new_cmap.extend(struct.pack(">HHI", 3, 1, 12)) # platform 3 (Windows), encoding 1 (Unicode), offset 12
    new_cmap.extend(cmap_sub4)

    # 11. Copy other required tables: 'name', 'OS/2', 'post'
    new_tables = {
        b'head': bytes(head_data),
        b'hhea': bytes(new_hhea),
        b'maxp': bytes(maxp_data),
        b'OS/2': data[tables[b'OS/2'][0] : tables[b'OS/2'][0] + tables[b'OS/2'][1]],
        b'hmtx': bytes(new_hmtx),
        b'cmap': bytes(new_cmap),
        b'loca': bytes(new_loca_bytes),
        b'glyf': bytes(new_glyf),
        b'name': data[tables[b'name'][0] : tables[b'name'][0] + tables[b'name'][1]],
        b'post': struct.pack(">IIIHHIIII", 0x00030000, 0, 0, 0, 0, 0, 0, 0, 0), # Post format 3.0 (no glyph names)
    }

    # 12. Assemble new SFNT TTF binary
    num_new_tables = len(new_tables)
    search_r = 16 * (1 << (num_new_tables.bit_length() - 1))
    entry_s = (num_new_tables.bit_length() - 1)
    range_s = num_new_tables * 16 - search_r

    out = bytearray()
    out.extend(struct.pack(">IHHHH", 0x00010000, num_new_tables, search_r, entry_s, range_s))

    # Table directory
    table_offset = 12 + num_new_tables * 16
    sorted_tags = sorted(new_tables.keys())
    for tag in sorted_tags:
        tdata = new_tables[tag]
        # Pad table to 4 bytes
        pad = (4 - (len(tdata) % 4)) % 4
        chk = 0
        for j in range(0, len(tdata), 4):
            chunk = tdata[j:j+4].ljust(4, b'\x00')
            chk = (chk + struct.unpack(">I", chunk)[0]) & 0xFFFFFFFF
        out.extend(struct.pack(">4sIII", tag, chk, table_offset, len(tdata)))
        table_offset += len(tdata) + pad

    for tag in sorted_tags:
        tdata = new_tables[tag]
        pad = (4 - (len(tdata) % 4)) % 4
        out.extend(tdata)
        out.extend(b'\x00' * pad)

    with open(dst_path, "wb") as f:
        f.write(out)
    print(f"Generated subset font '{dst_path}': {len(out)/1024:.1f} KB with {new_num_glyphs} glyphs.")

if __name__ == "__main__":
    locales_text = " ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,!?:;-_/()[]{}%*+<=>~#@&\"'|\\`^$€£¥§©®™°±µ•…–—"
    for p in glob.glob("assets/locales/*.json"):
        locales_text += open(p).read()

    chars = set(locales_text)
    subset_ttf("/Library/Fonts/Arial Unicode.ttf", "assets/fonts/game_font.ttf", chars)
