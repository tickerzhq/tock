/* How a program without Rust's standard library lies in its file: code and constants, then what is written to, one behind the other with nothing in between.
   Tables for unwinding are left out, as nothing here unwinds: a run that stops goes back in one step (bare.rs). */
ENTRY(_start)
SECTIONS {
  . = 0x400000 + SIZEOF_HEADERS;
  .text : { *(.text .text.*) }
  .rodata : { *(.rodata .rodata.*) }
  . = ALIGN(4096) + (. & 4095);
  .data : { *(.data .data.* .got .got.*) }
  .bss : { *(.bss .bss.* COMMON) }
  /DISCARD/ : { *(.eh_frame .eh_frame_hdr .gcc_except_table .gcc_except_table.* .comment .note .note.*) }
}
