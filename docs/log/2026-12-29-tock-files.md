# 2026-12-29: a program is a .tock file

Sami asked for the `.shi` files to go. 111 programs were renamed: the examples, the rules, the exploits, the lessons and the site's own pages.

- **Still `.shi`:** the archive (`bench/old`), the teaching study, whose files are hashed in its protocol, the recorded runs, and the programs in
  `tests/fixtures/old` that test the old name. `tests/files.rs` fails when any other program takes it.
- **Unchanged:** every rule's hash. A rule is hashed by what it says, not by its file. `SHI001` and the other codes stay, since tools and links
  depend on them.
- **Two languages, one ending.** The experimental language already used `.tock`. It has no types, so `tock` tells the two apart by reading the file.
  A test checks that on the programs of eight folders.
- **Links into GitHub** that name a `.shi` file stop working when this merges. tickerz.com has none.
